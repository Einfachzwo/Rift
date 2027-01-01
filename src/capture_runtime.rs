//! Rift's version-pinned, private copy of the game capture components.
//! Nothing here searches PATH, the registry or an installed OBS Studio.
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::CString,
    fs::{self, File},
    io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};

const FILES: &str = include_str!("../capture.sha256");
const BINARY: &str = "bin/64bit";
const CORE: &str = "bin/64bit/obs.dll";
const D3D: &str = "bin/64bit/libobs-d3d11.dll";
const MODULE: &str = "core/win-capture/win-capture.dll";
const DATA: &str = "core/win-capture/data";
const SHADERS: &str = "data/libobs/";
const HOOK: &str = "core/win-capture/data/graphics-hook64.dll";

fn root_for(executable: &Path) -> Option<PathBuf> {
    executable
        .is_absolute()
        .then(|| executable.parent().map(|dir| dir.join("capture")))
        .flatten()
}

fn package_root() -> Option<PathBuf> {
    root_for(&env::current_exe().ok()?)
}

fn complete(root: &Path) -> bool {
    [CORE, D3D, MODULE, HOOK]
        .iter()
        .all(|rel| root.join(rel).is_file())
        && root.join(SHADERS).is_dir()
}

pub fn available() -> bool {
    package_root().is_some_and(|root| complete(&root))
}

fn utf8(p: &Path) -> Result<CString, String> {
    let path = p
        .to_str()
        .ok_or("Unsupported capture path")?
        .replace('\\', "/");
    CString::new(path).map_err(|_| "Invalid capture path".into())
}

fn regular(path: &Path) -> Result<fs::Metadata, String> {
    let meta = path
        .symlink_metadata()
        .map_err(|_| "Missing capture component")?;
    if meta.file_attributes() & 0x400 != 0 {
        return Err("Capture path redirected".into());
    }
    Ok(meta)
}

fn verify(root: &Path, entries: &str) -> Result<(), String> {
    let mut expected = std::collections::BTreeMap::new();
    for line in entries.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, path) = line.split_once("  ").ok_or("Invalid capture manifest")?;
        if hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            || path.contains(['\\', ':'])
            || path.split('/').any(|p| matches!(p, "" | "." | ".."))
            || expected.insert(root.join(path), hash).is_some()
        {
            return Err("Invalid capture manifest".into());
        }
    }
    if expected.is_empty() || !regular(root)?.is_dir() {
        return Err("Missing capture package".into());
    }
    // Check the whole private tree. A directory copied from a desktop OBS
    // installation could include unrelated plug-ins or global Vulkan manifests.
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).map_err(|_| "Cannot read capture folder")? {
            let path = entry.map_err(|_| "Invalid capture entry")?.path();
            let meta = regular(&path)?;
            if meta.is_dir() {
                dirs.push(path);
                continue;
            }
            let hash = expected.remove(&path).ok_or("Unlisted capture file")?;
            if !meta.is_file() {
                return Err("Invalid capture file".into());
            }
            let mut reader = File::open(&path).map_err(|_| "Cannot open capture file")?;
            let mut state = Sha256::new();
            io::copy(&mut reader, &mut state).map_err(|_| "Cannot read capture file")?;
            if !format!("{:x}", state.finalize()).eq_ignore_ascii_case(hash) {
                return Err("Capture file checksum mismatch".into());
            }
        }
    }
    if !expected.is_empty() {
        return Err("Incomplete capture package".into());
    }
    Ok(())
}

pub struct Paths {
    pub bin: PathBuf,
    pub core: PathBuf,
    pub renderer: CString,
    pub module: CString,
    pub data: CString,
    pub shaders: CString,
    pub config: CString,
}
impl Paths {
    pub fn verified() -> Result<Self, String> {
        let root = package_root().ok_or("Missing application path")?;
        if !complete(&root) {
            return Err("Missing bundled game capture files".into());
        }
        verify(&root, FILES)?;
        // Keep the module's compatibility metadata out of the verified tree
        // and out of any OBS Studio user profile.
        let config = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or("Missing application data directory")?
            .join("RiftReplay")
            .join("CaptureCache");
        Ok(Self {
            bin: root.join(BINARY.replace('/', "\\")),
            core: root.join(CORE.replace('/', "\\")),
            renderer: utf8(&root.join(D3D))?,
            module: utf8(&root.join(MODULE))?,
            data: utf8(&root.join(DATA))?,
            shaders: utf8(&root.join(SHADERS))?,
            config: utf8(&config)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_only_the_private_copy() {
        let path = Path::new(r"D:\Test für Rift\Rift.exe");
        let root = root_for(path).unwrap();
        assert_eq!(root, Path::new(r"D:\Test für Rift\capture"));
        assert_eq!(
            utf8(&root.join(CORE)).unwrap().to_str().unwrap(),
            "D:/Test für Rift/capture/bin/64bit/obs.dll"
        );
        assert!(root_for(Path::new("Rift.exe")).is_none());
        for file in [CORE, D3D, MODULE, HOOK] {
            assert!(FILES
                .lines()
                .any(|line| line.split_once("  ").is_some_and(|(_, p)| p == file)));
        }
        assert!(!FILES.contains("obs-vulkan"));
        assert!(!FILES.contains("obs64.exe"));
    }
    #[test]
    fn rejects_missing_extra_or_corrupt_runtime_files() {
        let root = env::temp_dir().join(format!(
            "rift-package-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let data = b"capture fixture";
        let manifest = format!("{:x}  one.bin", Sha256::digest(data));
        let one = root.join("one.bin");
        let extra = root.join("other.bin");
        assert!(verify(&root, &manifest).is_err());
        fs::write(&one, data).unwrap();
        verify(&root, &manifest).unwrap();
        fs::write(&extra, data).unwrap();
        assert!(verify(&root, &manifest).is_err());
        fs::remove_file(extra).unwrap();
        fs::write(&one, b"altered").unwrap();
        assert!(verify(&root, &manifest).is_err());
        fs::remove_file(one).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
