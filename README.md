# 🪙 MozCoin

MozCoin is an experimental, quantum‑resistant cryptocurrency prototype written in Rust.  
It demonstrates how a blockchain ledger, wallet CLI, and node service can be built around **post‑quantum cryptography (PQC)** — specifically the Dilithium signature scheme.

> ⚠️ **Note:** This project is a research prototype. Current cryptography and ledger logic are placeholders. Do not use MozCoin for real financial transactions.

---

## ✨ Features

- **Crypto Module**  
  Abstracts signature schemes so they can be swapped later. Currently includes a placeholder Dilithium implementation.

- **Runtime**  
  Connects the crypto module to transaction validation and ledger state.

- **Ledger**  
  Simple in‑memory balances with `mint`, `transfer`, and `balance_of`.

- **Transaction**  
  Basic transaction struct with signature verification.

- **CLI Wallet**  
  Commands for key generation, balance checks, and transfers.

- **Node Service**  
  Demonstrates minting, transferring, and verifying transactions.

---

## 📦 Installation

Clone the repository:

```bash
git clone https://github.com/<your-org>/mozcoin.git
cd mozcoin
```

Build the project:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

---

## 🚀 Usage

### Run the Node

```bash
cargo run --bin node
```

Example output:

```
Starting MozCoin node...
MozCoin node running...
Initial balance of pub1: 1000
Initial balance of pub2: 1000
Transfer successful!
Final balance of pub1: 750
Final balance of pub2: 1250
```

### Wallet CLI

Generate a keypair:

```bash
cargo run --bin cli keygen
```

Check balance:

```bash
cargo run --bin cli balance <pubkey>
```

Transfer funds:

```bash
cargo run --bin cli transfer <from_priv> <to_pub> <amount>
```

---

## 🧪 Testing

MozCoin includes integration tests in the `tests/` folder:

- **Crypto tests**: keypair generation, signing, verification.  
- **Transaction tests**: creation and verification.  
- **Ledger tests**: minting, balances, transfers.

Run all tests:

```bash
cargo test
```

---

## 🛠 Roadmap

- Replace placeholder Dilithium with a real PQC library (e.g. PQClean/liboqs).  
- Implement proper balance updates and transaction validation.  
- Add persistent storage for ledger state.  
- Introduce networking between nodes.  
- Expand CLI with richer wallet functionality.

---

## 📄 License

This project is licensed under the MIT License. See `[Looks like the result wasn't safe to show. Let's switch things up and try something else!]` for details.

---

## 🤝 Contributing

Contributions are welcome!  
Please open issues or submit pull requests to help improve MozCoin.  
Check out the `CONTRIBUTING.md` and `STYLE_GUIDE.md` for coding standards.

---

## ⚠️ Disclaimer

MozCoin is for **educational and research purposes only**.  
It is not secure, audited, or suitable for production use.
```