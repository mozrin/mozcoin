use mozcoin::crypto_module::{DilithiumScheme, SignatureScheme, PublicKey, PrivateKey};

#[test]
fn test_generate_keypair() {
    let (pubkey, privkey): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    assert_eq!(pubkey.0.len(), 32);
    assert_eq!(privkey.0.len(), 64);
}

#[test]
fn test_sign_and_verify() {
    let (pubkey, privkey): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let message = b"hello mozcoin";
    let sig = DilithiumScheme::sign(message, &privkey);
    assert!(DilithiumScheme::verify(message, &sig, &pubkey));
}
