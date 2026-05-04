// MozCoin Token Logic
// Tracks balances and handles transfers

use super::crypto_module::PublicKey;
use crate::Transaction;
use std::collections::HashMap;

pub struct Ledger {
    balances: HashMap<String, u64>,
}

impl Ledger {
    pub fn new() -> Self {
        Ledger { balances: HashMap::new() }
    }

    pub fn mint(&mut self, account: &PublicKey, amount: u64) {
        let key = hex::encode(&account.0);
        let entry = self.balances.entry(key).or_insert(0);
        *entry += amount;
    }

    pub fn balance_of(&self, account: &PublicKey) -> u64 {
        let key = hex::encode(&account.0);
        *self.balances.get(&key).unwrap_or(&0)
    }

    pub fn transfer(&mut self, tx: &Transaction) -> bool {
        if !tx.verify() {
            return false; // invalid signature
        }

        let from_key = hex::encode(&tx.from.0);
        let to_key = hex::encode(&tx.to.0);

        let from_balance = self.balances.entry(from_key.clone()).or_insert(0);

        if *from_balance < tx.amount {
            return false; // insufficient funds
        }

        *from_balance -= tx.amount;
        let to_balance = self.balances.entry(to_key).or_insert(0);
        *to_balance += tx.amount;

        true
    }
}
