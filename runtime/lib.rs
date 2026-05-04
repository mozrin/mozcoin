// MozCoin Runtime
// Connects the crypto module to transaction validation

pub mod crypto_module;
pub mod mozcoin;

use crypto_module::{SignatureScheme, DilithiumScheme, PublicKey, PrivateKey, Signature};

pub struct Transaction {
    pub from: PublicKey,
    pub to: PublicKey,
    pub amount: u64,
    pub signature: Signature,
}

impl Transaction {
    pub fn new(from: PublicKey, to: PublicKey, amount: u64, private_key: &PrivateKey) -> Self {
        let message = format!("{}:{}:{}", hex::encode(&from.0), hex::encode(&to.0), amount);
        let sig = DilithiumScheme::sign(message.as_bytes(), private_key);
        Transaction { from, to, amount, signature: sig }
    }

    pub fn verify(&self) -> bool {
        let message = format!("{}:{}:{}", hex::encode(&self.from.0), hex::encode(&self.to.0), self.amount);
        DilithiumScheme::verify(message.as_bytes(), &self.signature, &self.from)
    }
}
