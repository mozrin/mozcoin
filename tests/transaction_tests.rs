use mozcoin::crypto_module::{DilithiumScheme, SignatureScheme, PublicKey, PrivateKey};
use mozcoin::Transaction;

#[test]
fn test_transaction_creation_and_verification() {
    let (pub1, priv1): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let (pub2, _priv2): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();

    let tx = Transaction::new(pub1.clone(), pub2.clone(), 100, &priv1);
    assert!(tx.verify());
}
