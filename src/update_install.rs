//! Windows 11, same-directory replacement. No installer process, script,
//! elevation or restart during gameplay. Only the running Rift.exe is changed.
use super::{digest, version, Failure, Package, Result, CURRENT, MAX_EXE};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::Path,
};
use windows_sys::Win32::{
    Foundation::{GENERIC_READ, GENERIC_WRITE},
    Storage::FileSystem::{
        FileRenameInfoEx, SetFileInformationByHandle, DELETE, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_RENAME_INFO,
    },
};

pub(super) fn supported(path: &Path) -> bool {
    path.is_absolute()
        && path
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("Rift.exe"))
        && path.parent().is_some_and(|dir| {
            dir.symlink_metadata().is_ok_and(|m| {
                m.is_dir() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
            })
        })
        && path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0)
}

pub(super) fn install(package: Package) -> Result<()> {
    let exe = env::current_exe().map_err(|_| Failure::Install)?;
    if !supported(&exe) {
        return Err(Failure::Install);
    }
    if version(&package.manifest.version) <= version(CURRENT)
        || !package.manifest.matches(&package.bytes)
    {
        return Err(Failure::Invalid);
    }
    replace(&exe, &package.bytes).map_err(|_| Failure::Install)
}

fn replace(exe: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = exe.with_file_name(format!(".rift-update-{}.tmp", std::process::id()));
    let backup = exe.with_file_name(format!("Rift-{CURRENT}.bak"));
    let mut file = OpenOptions::new()
        .access_mode(GENERIC_READ | GENERIC_WRITE | DELETE)
        .share_mode(0)
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        file.rewind()?;
        let mut saved = Vec::with_capacity(bytes.len());
        (&mut file)
            .take(MAX_EXE as u64 + 1)
            .read_to_end(&mut saved)?;
        if saved != bytes {
            return Err(io::Error::other("staged bytes changed"));
        }
        // Retain a manual recovery copy. Do not overwrite any existing
        // unrelated file, even if it happens to be named like our backup.
        match fs::hard_link(exe, &backup) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                let b = backup.symlink_metadata()?;
                if !b.is_file()
                    || b.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                    || b.len() > MAX_EXE as u64
                    || b.len() != exe.metadata()?.len()
                    || digest(&fs::read(&backup)?) != digest(&fs::read(exe)?)
                {
                    return Err(e);
                }
            }
            Err(e) => return Err(e),
        }
        publish(&file, exe)
    })();
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn publish(staged: &File, dest: &Path) -> io::Result<()> {
    // FileRenameInfoEx with REPLACE_IF_EXISTS | POSIX_SEMANTICS keeps the
    // old image mapping alive until exit. If unsupported, fail closed. Never
    // move the original aside first or leave a missing Rift.exe on failure.
    let name: Vec<u16> = dest.as_os_str().encode_wide().collect();
    let n = name.len() * 2;
    let size = size_of::<FILE_RENAME_INFO>() + n;
    let mut aligned = vec![0usize; size.div_ceil(size_of::<usize>())];
    let info = aligned.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // Buffer is pointer-aligned and includes space for the trailing UTF-16
    // filename. FileNameLength excludes the optional terminator.
    unsafe {
        (*info).Anonymous.Flags = 0x1 | 0x2;
        (*info).FileNameLength = n as u32;
        let to = info
            .cast::<u8>()
            .add(offset_of!(FILE_RENAME_INFO, FileName))
            .cast::<u16>();
        std::ptr::copy_nonoverlapping(name.as_ptr(), to, name.len());
        if SetFileInformationByHandle(
            staged.as_raw_handle(),
            FileRenameInfoEx,
            info.cast(),
            size as u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::Command,
        sync::atomic::{AtomicU32, Ordering},
    };
    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = env::temp_dir().join(format!(
                "Rift Update Test ä-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            for file in ["Rift.exe".to_string(), format!("Rift-{CURRENT}.bak")] {
                let _ = fs::remove_file(self.0.join(file));
            }
            let _ = fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn unrelated_backup_is_preserved_and_live_app_survives() {
        let dir = Scratch::new();
        let exe = dir.0.join("Rift.exe");
        let backup = dir.0.join(format!("Rift-{CURRENT}.bak"));
        fs::write(&exe, b"old").unwrap();
        fs::write(&backup, b"unrelated").unwrap();
        assert!(replace(&exe, b"new").is_err());
        assert_eq!(fs::read(backup).unwrap(), b"unrelated");
        assert_eq!(fs::read(exe).unwrap(), b"old");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }

    #[test]
    fn replacing_an_executing_image_preserves_original() {
        let dir = Scratch::new();
        let exe = dir.0.join("Rift.exe");
        let original = env::current_exe().unwrap();
        fs::copy(&original, &exe).unwrap();
        assert!(supported(&exe));
        assert!(!supported(&dir.0.join("else.exe")));
        let status = Command::new(&exe)
            .args([
                "--exact",
                "update::install::tests::replace_only_test_copy",
                "--ignored",
                "--nocapture",
            ])
            .env("RIFT_TEST_COPY_PID", std::process::id().to_string())
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(
            digest(&fs::read(&exe).unwrap()),
            digest(&crate::update::tests::fixture_exe(
                fs::read(&original).unwrap()
            ))
        );
        assert_eq!(
            fs::read(dir.0.join(format!("Rift-{CURRENT}.bak"))).unwrap(),
            fs::read(original).unwrap()
        );
    }

    #[test]
    #[ignore = "subprocess-only fixture"]
    fn replace_only_test_copy() {
        let Some(pid) = env::var("RIFT_TEST_COPY_PID")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
        else {
            return;
        };
        let exe = env::current_exe().unwrap();
        let dir = exe.parent().unwrap();
        assert_eq!(dir.parent(), Some(env::temp_dir().as_path()));
        assert!(dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(&format!("Rift Update Test ä-{pid}-")));
        assert!(supported(&exe));
        let current = fs::read(&exe).unwrap();
        let mut updater = crate::update::Updater::new(true, true, dir);
        let candidate = crate::update::tests::fixture_exe(current.clone());
        updater.state =
            crate::update::State::Done(crate::update::tests::simulate(candidate, false));
        assert_eq!(updater.info()["status"], "ready");
        assert_eq!(digest(&fs::read(&exe).unwrap()), digest(&current));
        updater.finish(dir);
        assert!(!dir.join("update-failed").exists());
    }
}
