// MozCoin CLI Wallet
// Provides basic commands: keygen, balance, transfer

use mozcoin::crypto_module::{DilithiumScheme, SignatureScheme, PublicKey, PrivateKey};
use mozcoin::Transaction;
use mozcoin::mozcoin::Ledger;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cli <command> [options]");
        println!("Commands:");
        println!("  keygen                Generate a new keypair");
        println!("  balance <pubkey>      Show balance of account");
        println!("  transfer <from_priv> <to_pub> <amount>");
        return;
    }

    let command = &args[1];
    let mut ledger = Ledger::new();

    match command.as_str() {
        "keygen" => {
            let (pubkey, privkey): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
            println!("Public Key: {}", hex::encode(pubkey.0));
            println!("Private Key: {}", hex::encode(privkey.0));
        }
        "balance" => {
            if args.len() < 3 {
                println!("Usage: cli balance <pubkey>");
                return;
            }
            let pubkey_bytes = hex::decode(&args[2]).unwrap();
            let pubkey = PublicKey(pubkey_bytes);
            println!("Balance: {}", ledger.balance_of(&pubkey));
        }
        "transfer" => {
            if args.len() < 5 {
                println!("Usage: cli transfer <from_priv> <to_pub> <amount>");
                return;
            }
            let from_priv_bytes = hex::decode(&args[2]).unwrap();
            let from_priv = PrivateKey(from_priv_bytes);
            let to_pub_bytes = hex::decode(&args[3]).unwrap();
            let to_pub = PublicKey(to_pub_bytes);
            let amount: u64 = args[4].parse().unwrap();

            // For demo, mint some funds first
            let (from_pub, _): (PublicKey, PrivateKey) = DilithiumScheme::generate_keypair();
            ledger.mint(&from_pub, 1000);

            let tx = Transaction::new(from_pub.clone(), to_pub.clone(), amount, &from_priv);

            if ledger.transfer(&tx) {
                println!("Transfer successful!");
            } else {
                println!("Transfer failed!");
            }
        }
        _ => println!("Unknown command"),
    }
}
