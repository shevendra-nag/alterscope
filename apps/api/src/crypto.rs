use aes_gcm::{
    aead::{rand_core::RngCore, Aead, OsRng},
    Aes256Gcm, KeyInit, Nonce,
};
use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};

#[derive(Clone)]
pub struct Crypto {
    key: [u8; 32],
}

impl Crypto {
    pub fn new(encoded_key: &str) -> Result<Self> {
        let decoded = STANDARD.decode(encoded_key).context("ENCRYPTION_KEY must be base64")?;
        let key: [u8; 32] = decoded.try_into().map_err(|_| anyhow::anyhow!("ENCRYPTION_KEY must decode to exactly 32 bytes"))?;
        Ok(Self { key })
    }

    pub fn encrypt(&self, value: &str) -> Result<String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key).expect("32-byte key");
        let mut nonce_bytes = [0_u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce_bytes), value.as_bytes())
            .map_err(|_| anyhow::anyhow!("encryption failed"))?;
        let mut result = nonce_bytes.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(STANDARD.encode(result))
    }

    pub fn decrypt(&self, encoded: &str) -> Result<String> {
        let raw = STANDARD.decode(encoded).context("invalid stored encrypted data")?;
        if raw.len() < 12 + 16 { bail!("invalid stored encrypted data length"); }
        let (nonce, ciphertext) = raw.split_at(12);
        let cipher = Aes256Gcm::new_from_slice(&self.key).expect("32-byte key");
        let plaintext = cipher.decrypt(Nonce::from_slice(nonce), ciphertext)
            .map_err(|_| anyhow::anyhow!("could not decrypt stored connection"))?;
        Ok(String::from_utf8(plaintext).context("stored connection is not UTF-8")?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypt_decrypt_without_plaintext_leakage() {
        let key = STANDARD.encode([7_u8; 32]);
        let crypto = Crypto::new(&key).unwrap();
        let secret = "postgresql://reader:password@localhost/warehouse";
        let sealed = crypto.encrypt(secret).unwrap();
        assert!(!sealed.contains("password"));
        assert_ne!(sealed, crypto.encrypt(secret).unwrap());
        assert_eq!(crypto.decrypt(&sealed).unwrap(), secret);
    }
    #[test]
    fn rejects_incorrect_key_length() {
        assert!(Crypto::new(&STANDARD.encode([1_u8; 12])).is_err());
    }
}
