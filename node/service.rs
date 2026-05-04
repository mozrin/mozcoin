// node/service.rs

use mozcoin::Transaction;
use mozcoin::crypto_module::{DilithiumScheme, SignatureScheme, PublicKey, PrivateKey};
use mozcoin::mozcoin::Ledger;

pub fn run_node() {
    println!("MozCoin node running...");

    let (pub1, priv1): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
    let (pub2, _priv2): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();

    let mut ledger = Ledger::new();
    ledger.mint(&pub1, 1000);

    println!("Initial balance of pub1: {}", ledger.balance_of(&pub1));
    println!("Initial balance of pub2: {}", ledger.balance_of(&pub2));

    let tx = Transaction::new(pub1.clone(), pub2.clone(), 250, &priv1);

    if ledger.transfer(&tx) {
        println!("Transfer successful!");
    } else {
        println!("Transfer failed!");
    }

    println!("Final balance of pub1: {}", ledger.balance_of(&pub1));
    println!("Final balance of pub2: {}", ledger.balance_of(&pub2));
}
