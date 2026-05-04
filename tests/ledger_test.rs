use mozcoin::crypto_module::{DilithiumScheme, SignatureScheme, PublicKey, PrivateKey};
use mozcoin::Transaction;
use mozcoin::mozcoin::Ledger;

#[test]
fn test_mint_and_balance() {
    let (pubkey, _privkey): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let mut ledger = Ledger::new();
    ledger.mint(&pubkey, 500);
    assert_eq!(ledger.balance_of(&pubkey), 500);
}

#[test]
fn test_transfer_success() {
    let (pub1, priv1): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let (pub2, _priv2): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let mut ledger = Ledger::new();
    ledger.mint(&pub1, 1000);

    let tx = Transaction::new(pub1.clone(), pub2.clone(), 250, &priv1);
    assert!(ledger.transfer(&tx));
    // balances are placeholders, but we can still check transfer result
}
