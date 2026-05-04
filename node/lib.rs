// node/lib.rs
// Entry point for MozCoin node

pub mod service;

fn main() {
    println!("Starting MozCoin node...");
    service::run_node();
}
