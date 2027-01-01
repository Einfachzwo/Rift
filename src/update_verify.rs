//! Accept only signed Windows x64 builds that use the installed capture ABI.
//! Signatures use Windows CNG ECDSA P-256, SHA-256 and fixed-width r || s.
use super::{digest, version, Failure, Result, MAX_EXE};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Security::Cryptography::*;

const PUBLIC: &str = include_str!("../update-public.hex");
const CAPTURE: &[u8] = include_bytes!("../capture.sha256");

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    format: u8,
    pub version: String,
    pub size: usize,
    pub sha256: String,
    capture: String,
    signature: String,
}

fn hex<const N: usize>(s: &str) -> Result<[u8; N]> {
    if s.len() != 2 * N
        || !s
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err(Failure::Invalid);
    }
    let mut out = [0; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| Failure::Invalid)?;
    }
    Ok(out)
}

fn verify(public: &[u8; 72], message: &[u8], signature: &[u8; 64]) -> bool {
    if &public[..8] != b"ECS1\x20\0\0\0" {
        return false;
    }
    let hash = Sha256::digest(message);
    let mut algorithm = null_mut();
    let mut key = null_mut();
    // Fixed-size inputs live through the synchronous calls. All handles are
    // owned here and released even after a failed import or verification.
    unsafe {
        if BCryptOpenAlgorithmProvider(&mut algorithm, BCRYPT_ECDSA_P256_ALGORITHM, null(), 0) != 0
        {
            return false;
        }
        let ok = if BCryptImportKeyPair(
            algorithm,
            null_mut(),
            BCRYPT_ECCPUBLIC_BLOB,
            &mut key,
            public.as_ptr(),
            public.len() as u32,
            0,
        ) == 0
        {
            let rc = BCryptVerifySignature(
                key,
                null(),
                hash.as_ptr(),
                hash.len() as u32,
                signature.as_ptr(),
                signature.len() as u32,
                0,
            );
            BCryptDestroyKey(key);
            rc == 0
        } else {
            false
        };
        BCryptCloseAlgorithmProvider(algorithm, 0);
        ok
    }
}

impl Manifest {
    pub fn parse(json: &[u8], expected: &str) -> Result<Self> {
        Self::parse_with_key(json, expected, &hex(PUBLIC.trim())?)
    }

    pub(super) fn parse_with_key(json: &[u8], expected: &str, key: &[u8; 72]) -> Result<Self> {
        let m: Self = serde_json::from_slice(json).map_err(|_| Failure::Invalid)?;
        if m.format != 1
            || m.version != expected
            || version(&m.version).is_none()
            || !(4096..=MAX_EXE).contains(&m.size)
        {
            return Err(Failure::Invalid);
        }
        hex::<32>(&m.sha256)?;
        hex::<32>(&m.capture)?;
        let canonical = format!(
            "Rift update v1\nEinfachzwo/Rift\nwindows-x64\n{}\n{}\n{}\n{}\n",
            m.version, m.size, m.sha256, m.capture
        );
        if !verify(key, canonical.as_bytes(), &hex(&m.signature)?) {
            return Err(Failure::Invalid);
        }
        if m.capture != digest(CAPTURE) {
            return Err(Failure::Runtime);
        }
        Ok(m)
    }

    pub fn matches(&self, bytes: &[u8]) -> bool {
        if bytes.len() != self.size
            || bytes.len() < 4096
            || &bytes[..2] != b"MZ"
            || digest(bytes) != self.sha256
        {
            return false;
        }
        let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
        pe >= 64
            && pe <= bytes.len() - 26
            && &bytes[pe..pe + 6] == b"PE\0\0\x64\x86"
            && bytes[pe + 24..pe + 26] == [0x0b, 0x02]
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::json;

    // Ephemeral test key only. No signing key is needed to run tests in a clone.
    pub(crate) fn sign(data: &[u8]) -> ([u8; 72], String) {
        let mut algorithm = null_mut();
        let mut key = null_mut();
        let mut public = [0; 72];
        let mut signature = [0u8; 64];
        let hash = Sha256::digest(data);
        let mut n = 0;
        unsafe {
            assert_eq!(
                BCryptOpenAlgorithmProvider(&mut algorithm, BCRYPT_ECDSA_P256_ALGORITHM, null(), 0),
                0
            );
            assert_eq!(BCryptGenerateKeyPair(algorithm, &mut key, 256, 0), 0);
            assert_eq!(BCryptFinalizeKeyPair(key, 0), 0);
            assert_eq!(
                BCryptExportKey(
                    key,
                    null_mut(),
                    BCRYPT_ECCPUBLIC_BLOB,
                    public.as_mut_ptr(),
                    72,
                    &mut n,
                    0
                ),
                0
            );
            assert_eq!(n, 72);
            assert_eq!(
                BCryptSignHash(
                    key,
                    null(),
                    hash.as_ptr(),
                    32,
                    signature.as_mut_ptr(),
                    64,
                    &mut n,
                    0
                ),
                0
            );
            assert_eq!(n, 64);
            BCryptDestroyKey(key);
            BCryptCloseAlgorithmProvider(algorithm, 0);
        }
        (
            public,
            signature.iter().map(|b| format!("{b:02x}")).collect(),
        )
    }

    #[test]
    fn checks_publisher_version_size_signature_and_content() {
        let mut bytes = vec![0; 4096];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[60] = 128;
        bytes[128..134].copy_from_slice(b"PE\0\0\x64\x86");
        bytes[152..154].copy_from_slice(&[11, 2]);
        let sha = digest(&bytes);
        let capture = digest(CAPTURE);
        let (key, sig) = sign(
            format!(
                "Rift update v1\nEinfachzwo/Rift\nwindows-x64\n1.2.3\n4096\n{sha}\n{capture}\n"
            )
            .as_bytes(),
        );
        let meta = json!({"format":1,"version":"1.2.3","size":4096,"sha256":sha,"capture":capture,"signature":sig});
        let raw = serde_json::to_vec(&meta).unwrap();
        let m = Manifest::parse_with_key(&raw, "1.2.3", &key).unwrap();
        assert!(m.matches(&bytes));
        bytes[85] ^= 1;
        assert!(!m.matches(&bytes));
        assert!(!m.matches(&bytes[1..]));
        assert!(Manifest::parse(&raw, "1.2.3").is_err());
        assert!(Manifest::parse_with_key(&raw, "1.2.4", &key).is_err());
        for (field, val) in [
            ("size", json!(4100)),
            ("signature", json!("0".repeat(128))),
            ("capture", json!("0".repeat(64))),
            ("url", json!("bad")),
            ("sha256", json!("1".repeat(64))),
        ] {
            let mut bad = meta.clone();
            bad[field] = val;
            assert!(
                Manifest::parse_with_key(&serde_json::to_vec(&bad).unwrap(), "1.2.3", &key)
                    .is_err()
            );
        }
    }

    #[test]
    fn signed_runtime_change_requires_full_package() {
        let sha = "1".repeat(64);
        let capture = "2".repeat(64);
        let (key, sig) = sign(
            format!(
                "Rift update v1\nEinfachzwo/Rift\nwindows-x64\n1.2.3\n4096\n{sha}\n{capture}\n"
            )
            .as_bytes(),
        );
        let raw=serde_json::to_vec(&json!({"format":1,"version":"1.2.3","size":4096,"sha256":sha,"capture":capture,"signature":sig})).unwrap();
        assert_eq!(
            Manifest::parse_with_key(&raw, "1.2.3", &key).unwrap_err(),
            Failure::Runtime
        );
    }
}
