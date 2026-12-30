//! One application-specific generic credential per Windows user, local to this PC.
use crate::native::wide;
use serde::{Deserialize, Serialize};
use windows_sys::Win32::{
    Foundation::{GetLastError, ERROR_NOT_FOUND},
    Security::Credentials::*,
};
use zeroize::{Zeroize, Zeroizing};

#[derive(Serialize, Deserialize)]
pub(super) struct Login {
    pub school: String,
    pub user: String,
    pub password: String,
}
impl Drop for Login {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}
const FAILED: &str = "Správce pověření Windows není dostupný. Přihlášení nebylo změněno.";
const INVALID: &str = "Uložené přihlášení nelze načíst. Zapomeňte účet a přihlaste se znovu.";
#[derive(Default)]
pub(super) struct Vault {
    #[cfg(test)]
    suffix: String,
}
impl Vault {
    fn key(&self) -> Vec<u16> {
        #[cfg(not(test))]
        {
            wide("ZZU/EduPage/v1")
        }
        #[cfg(test)]
        {
            assert!(!self.suffix.is_empty());
            wide(&format!("ZZU-test/{}/{}", std::process::id(), self.suffix))
        }
    }
    pub fn save(&self, login: &Login) -> Result<(), String> {
        let mut key = self.key();
        let mut data = Zeroizing::new(serde_json::to_vec(login).map_err(|_| FAILED)?);
        if data.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
            return Err("Přihlášení je pro uložení příliš dlouhé.".into());
        }
        let mut name = wide("ŽZU – EduPage");
        unsafe {
            let mut cred: CREDENTIALW = std::mem::zeroed();
            cred.Type = CRED_TYPE_GENERIC;
            cred.TargetName = key.as_mut_ptr();
            cred.UserName = name.as_mut_ptr();
            cred.Persist = CRED_PERSIST_LOCAL_MACHINE;
            cred.CredentialBlob = data.as_mut_ptr();
            cred.CredentialBlobSize = data.len() as u32;
            if CredWriteW(&cred, 0) == 0 {
                return Err(FAILED.into());
            }
        }
        Ok(())
    }
    pub fn load(&self) -> Result<Option<Login>, String> {
        let mut out = std::ptr::null_mut();
        unsafe {
            if CredReadW(self.key().as_ptr(), CRED_TYPE_GENERIC, 0, &mut out) == 0 {
                if GetLastError() == ERROR_NOT_FOUND {
                    return Ok(None);
                }
                return Err(FAILED.into());
            }
            let c = &*out;
            let result = if c.CredentialBlob.is_null()
                || c.CredentialBlobSize > CRED_MAX_CREDENTIAL_BLOB_SIZE
            {
                Err(INVALID.into())
            } else {
                let bytes =
                    std::slice::from_raw_parts_mut(c.CredentialBlob, c.CredentialBlobSize as usize);
                let result = serde_json::from_slice::<Login>(bytes)
                    .map(Some)
                    .map_err(|_| INVALID.to_owned());
                bytes.zeroize();
                result
            };
            CredFree(out.cast());
            result
        }
    }
    pub fn forget(&self) -> Result<(), String> {
        unsafe {
            if CredDeleteW(self.key().as_ptr(), CRED_TYPE_GENERIC, 0) == 0
                && GetLastError() != ERROR_NOT_FOUND
            {
                return Err("Účet se nepodařilo odebrat ze Správce pověření Windows.".into());
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn isolated() -> Self {
        Self {
            suffix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
                .to_string(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credential_round_trip() {
        let v = Vault::isolated();
        assert!(v.load().unwrap().is_none());
        let l = Login {
            school: "skola".into(),
            user: "Příliš".into(),
            password: "  test-only λ ".into(),
        };
        v.save(&l).unwrap();
        let read = v.load();
        v.forget().unwrap();
        assert!(v.load().unwrap().is_none());
        let saved = read.unwrap().unwrap();
        assert!(saved.password == l.password && saved.school == l.school && saved.user == l.user);
    }
}
