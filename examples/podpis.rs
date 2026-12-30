//! Podepisuje pouze vydání sestavené pro aktuální verzi balíčku.
use sha2::{Digest, Sha256};
use std::{fs, path::Path, ptr::null};
use windows_sys::Win32::Security::Cryptography::*;
fn main() {
    let name = windows_sys::core::w!("piticko-kvalita.ZZU.v1");
    let init = std::env::args().nth(1).as_deref() == Some("vytvorit");
    let (mut provider, mut key, mut len) = (0, 0, 0);
    let file = Path::new("src/aktualizace.pub");
    unsafe {
        assert_eq!(
            NCryptOpenStorageProvider(&mut provider, MS_KEY_STORAGE_PROVIDER, 0),
            0
        );
        if init {
            assert!(!file.exists(), "Veřejný klíč již existuje.");
            assert_eq!(
                NCryptCreatePersistedKey(
                    provider,
                    &mut key,
                    BCRYPT_ECDSA_P256_ALGORITHM,
                    name,
                    0,
                    0
                ),
                0
            );
            assert_eq!(NCryptFinalizeKey(key, 0), 0);
        } else {
            assert_eq!(
                NCryptOpenKey(provider, &mut key, name, 0, 0),
                0,
                "V profilu chybí podpisový klíč ŽZU."
            );
        }
        let mut public = [0; 72];
        assert_eq!(
            NCryptExportKey(
                key,
                0,
                BCRYPT_ECCPUBLIC_BLOB,
                null(),
                public.as_mut_ptr(),
                72,
                &mut len,
                0
            ),
            0
        );
        assert_eq!(len, 72);
        if init {
            fs::write(file, public).unwrap();
        } else {
            assert_eq!(fs::read(file).unwrap(), public);
            let v = env!("CARGO_PKG_VERSION");
            let filename = format!("ZZU-{v}-instalace-x64.exe");
            let path = Path::new("target/vydani");
            use windows_sys::Win32::Storage::FileSystem::*;
            let exe = path.join(&filename);
            let lock = std::os::windows::fs::OpenOptionsExt::share_mode(
                fs::OpenOptions::new().read(true),
                1,
            )
            .open(&exe)
            .unwrap();
            let name: Vec<u16> = exe.to_str().unwrap().encode_utf16().chain([0]).collect();
            let size = GetFileVersionInfoSizeW(name.as_ptr(), std::ptr::null_mut());
            assert!(size > 0);
            let mut info = vec![0u8; size as usize];
            assert_ne!(
                GetFileVersionInfoW(name.as_ptr(), 0, size, info.as_mut_ptr().cast()),
                0
            );
            let mut fixed = std::ptr::null_mut();
            assert_ne!(
                VerQueryValueW(
                    info.as_ptr().cast(),
                    windows_sys::core::w!("\\"),
                    &mut fixed,
                    &mut len
                ),
                0
            );
            assert!(len as usize >= std::mem::size_of::<VS_FIXEDFILEINFO>());
            let f = std::ptr::read_unaligned(fixed.cast::<VS_FIXEDFILEINFO>());
            assert_eq!(
                format!(
                    "{}.{}.{}.{}",
                    f.dwFileVersionMS >> 16,
                    f.dwFileVersionMS & 65535,
                    f.dwFileVersionLS >> 16,
                    f.dwFileVersionLS & 65535
                ),
                format!("{v}.0")
            );
            let bytes = fs::read(&exe).unwrap();
            drop(lock);
            let hash = format!("{:x}", Sha256::digest(bytes));
            let payload = format!("ZZU-x64-v1\n{v}\n{hash}\n");
            let digest = Sha256::digest(payload.as_bytes());
            let mut sig = [0; 64];
            assert_eq!(
                NCryptSignHash(
                    key,
                    null(),
                    digest.as_ptr(),
                    32,
                    sig.as_mut_ptr(),
                    64,
                    &mut len,
                    0
                ),
                0
            );
            assert_eq!(len, 64);
            let mut manifest = payload.into_bytes();
            manifest.extend_from_slice(&sig);
            fs::write(path.join("ZZU-aktualizace.bin"), manifest).unwrap();
            fs::write(path.join("SHA256.txt"), format!("{hash}  {filename}\n")).unwrap();
            println!("Podepsána verze {v}, SHA-256 {hash}");
        }
        NCryptFreeObject(key);
        NCryptFreeObject(provider);
    }
}
