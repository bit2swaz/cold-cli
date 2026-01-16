# **Technical Specification: `cold-cli**`

### **Secure, Offline-First HD Wallet Generator & Signing Tool**

**Version:** 1.0.0 (Security & Interop Update)
**Status:** Approved
**Author:** Aditya Mishra (bit2swaz)
**Date:** January 15, 2026

---

## **1. Abstract**

`cold-cli` is a command-line utility designed for the secure, offline generation of Hierarchical Deterministic (HD) wallets and the signing of arbitrary transaction payloads. Built in Rust, it emphasizes **memory hygiene**, type-strict error handling, and ecosystem interoperability.

Unlike standard wallet generators, `cold-cli` implements a **"Scorched Earth" memory policy**: sensitive key material is programmatically zeroized (overwritten with `0x00`) from RAM immediately upon struct drop. This mitigation prevents sensitive data leaks via core dumps, debugger inspection, or swap file persistence.

## **2. System Architecture**

The project follows a **Library-First Architecture** with a strict security boundary.

### **2.1 Component Overview**

* **`cold-lib` (Library Crate - `src/lib.rs`)**:
* **Role:** The "Trusted Computing Base." Handles all secrets.
* **Dependencies:** `bip39`, `hmac`, `sha2`, `k256`, `ed25519-dalek`, `thiserror`, `serde`, `bincode`, **`zeroize`**.
* **State:** Implements `ZeroizeOnDrop` for all sensitive structs.


* **`cold-bin` (Binary Crate - `src/main.rs`)**:
* **Role:** User Interface.
* **Dependencies:** `clap`, `cold-lib`, `dialoguer`.
* **Constraint:** Does not hold sensitive data longer than necessary for I/O.



---

## **3. Cryptographic Specification**

### **3.1 Standards Compliance**

* **Mnemonic:** BIP-39 (12/24 words) + Optional Passphrase (Salt).
* **Seed:** PBKDF2-HMAC-SHA512 (2048 rounds).
* **Memory Security:** crate `zeroize` implementation for best-effort memory wiping.

### **3.2 Derivation Paths (Updated for Interoperability)**

The tool supports deterministic derivation for Ethereum (EVM) and Solana (SVM). We adhere to the "Phantom/Solflare" standard for Solana to ensure keys generated here can be imported into browser extension wallets.

| Network | Curve | Derivation Path | Nuance |
| --- | --- | --- | --- |
| **Ethereum** | Secp256k1 | `m / 44' / 60' / 0' / 0 / i` | Standard BIP-44. <br>

<br>`0'` = Account, `0` = Change, `i` = Index. |
| **Solana** | Ed25519 | `m / 44' / 501' / i' / 0'` | Ecosystem Standard.<br>

<br>`i'` = Account (Hardened), `0'` = Change (Hardened). |

> **Critical Note:** Solana requires hardened derivation at the Account level (). Unlike Ethereum, where we iterate the *Index* (`.../0/i`), for Solana we iterate the *Account* (`.../i'/0'`).

### **3.3 Transaction Signing Model**

To simulate real-world blockchain interaction, `cold-cli` signs strict binary payloads.

**The Transaction Structure:**

```rust
#[derive(Serialize, Deserialize, Debug)]
struct MockTransaction {
    to: String,      // Recipient Address
    amount: u64,     // Lamports / Wei
    nonce: u64,      // Replay protection
}

```

**Signing Flow:**

1. **Serialization:** `MockTransaction`  `bincode` (Little Endian Bytes).
2. **Digest:**
* **ETH:**  is signed.
* **SOL:** Raw  are signed (Ed25519 pure).



---

## **4. User Interface (CLI) Specification**

**Output Strategy:**

1. **Default:** Write to `wallet.json`.
2. **Permission Lock:** File MUST be written with `0600` (Read/Write for Owner only).
3. **Override:** `--json` flag prints to `stdout` (User assumes risk).

### **4.1 Commands**

#### **A. `generate**`

* **Arguments:**
* `-c, --count <N>`: Number of accounts (default: 1).
* `--coin <COIN>`: `eth`, `sol` (default: both).
* `-o, --output <PATH>`: output file path (default: `wallet.json`).


* **Interactive TUI:**
* If arguments missing, prompt: *"Select Chain"*, *"How many wallets?"*, *"Enter Passphrase (hidden input)"*.


* **Output:** JSON file containing `WalletOutput` struct.

#### **B. `restore**`

* Same arguments as `generate` + `--mnemonic "string"`.

#### **C. `sign**`

* **Arguments:** `--wallet <PATH>`, `--to <ADDR>`, `--amount <U64>`.
* **Behavior:** Loads wallet, finds the matching address (or defaults to index 0), signs payload, prints Hex signature.

---

## **5. Technical Implementation Details**

### **5.1 Security: Memory Zeroizing**

We mitigate the "Cold Boot" and "Core Dump" attack vectors using the `zeroize` crate.

**Requirement:** All structs containing Private Keys or Mnemonics must derive `Zeroize` and `ZeroizeOnDrop`.

```rust
use zeroize::{Zeroize, ZeroizeOnDrop};
use serde::Serialize;

#[derive(Serialize, Zeroize, ZeroizeOnDrop)]
pub struct Account {
    #[zeroize(skip)] // Public info doesn't strictly need zeroizing, but good practice to consider
    pub coin: String, 
    
    #[zeroize(skip)]
    pub public_address: String,
    
    // CRITICAL: This memory must be wiped on Drop
    pub private_key: String, 
}

#[derive(Serialize, Zeroize, ZeroizeOnDrop)]
pub struct WalletOutput {
    pub mnemonic: String, // CRITICAL
    pub accounts: Vec<Account>,
}

```

### **5.2 Error Handling (`src/error.rs`)**

Strict usage of `thiserror` to define domain errors.

```rust
#[derive(Error, Debug)]
pub enum ColdWalletError {
    #[error("BIP39 Error: {0}")]
    Mnemonic(#[from] bip39::Error),
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Crypto Error: {0}")]
    Crypto(String), // For specific derivation failures
}

```

---

## **6. Development Roadmap**

### **Phase 1: The Core (Library)**

* [ ] Initialize `cold-cli` workspace.
* [ ] Add `zeroize = { version = "1", features = ["derive"] }`.
* [ ] Implement `generate_mnemonic` with `Zeroize` support.
* [ ] Implement **Solana Iterator**: `0..n.map(|i| derive("m/44'/501'/{i}'/0'"))`.
* [ ] Implement **Ethereum Iterator**: `0..n.map(|i| derive("m/44'/60'/0'/0/{i}"))`.

### **Phase 2: The Logic (Signing & Serde)**

* [ ] Define `MockTransaction`.
* [ ] Implement `bincode` serialization.
* [ ] Implement signing logic (Ed25519 vs Secp256k1).

### **Phase 3: The Interface (CLI)**

* [ ] Implement `clap` commands.
* [ ] Implement File I/O with `std::os::unix::fs::PermissionsExt`.
* [ ] **TUI Integration:** Use `dialoguer` for hidden passphrase input.

### **Phase 4: Safety & Validation**

* [ ] **Test:** Generate a seed, import to Phantom/Metamask to verify address matches (Interoperability Test).
* [ ] **Test:** Verify `wallet.json` permissions are `-rw-------`.

---

## **7. Definition of Done**

1. User can generate 5 keys for Solana, import the seed into Phantom, and see the *exact same* 5 addresses.
2. If the program panics, no plaintext keys are visible in the memory dump (Zeroize check).
3. Transaction signature can be verified by an external script (e.g., a simple Node.js script using `web3.js` or `@solana/web3.js`).
