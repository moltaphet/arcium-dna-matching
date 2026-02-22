# 🧬 Arcium Shielded Genomics
**Privacy-Preserving DNA Sequence Matching via Multi-Party Computation (MPC)**

Arcium Shielded Genomics is a specialized engine designed for the secure analysis of genomic data. By leveraging the Arcium Network, this project enables the comparison of highly sensitive DNA sequences without ever exposing the raw genetic code to researchers, platforms, or third parties.

---

## 🛡️ The Challenge: The DNA Privacy Paradox
Genomic data is the ultimate identifier—it is uniquely yours and cannot be changed.
* **The Risk**: Sharing DNA for research or ancestry tracing currently requires giving up raw data, which can lead to genetic discrimination or permanent privacy breaches.
* **The Arcium Solution**: We move the matching logic into a "Shielded State." DNA nucleotides are processed as encrypted secret shares, ensuring that only the final similarity percentage is revealed.

---

## ✨ Key Technical Features
* **Encrypted Sequence Matching**: Compares `Nucleotide` sequences (A, C, G, T) in a shielded environment.
* **Confidential Hamming Distance**: Uses a privacy-preserving variation of the Hamming distance algorithm to calculate similarity scores.
* **Owner-Controlled Access**: Only authorized entities can trigger a match request between specific genomic samples.

---

## ⚙️ How It Works
1. **Shielded Ingestion**: DNA samples are converted into `ShieldedGenotype` structs and encrypted using Arcium's MPC cluster.
2. **Confidential Computation**: The engine iterates through the encrypted sequences, counting matches without decrypting individual bases.
3. **Authorized Disclosure**: The final similarity score is revealed to the participants with a cryptographic proof of integrity.

---

## 🚀 Getting Started

### Prerequisites
* Rust & Cargo (Latest Stable)
* Arcium SDK (Integrated via simulation)

### Installation
```bash
git clone [https://github.com/](https://github.com/moltaphet/arcium-dna-matching)
cd arcium-dna-matching

```

### Running the Confidential Simulation

To verify the engine's ability to match encrypted sequences while maintaining data privacy, run the included test suite:

```bash
cargo test -- --nocapture

```

---

## 🛠 Project Structure

* `src/main.rs`: Core genomics engine and MPC matching logic.
* `Cargo.toml`: Project dependencies and metadata.
* `.gitignore`: Ensuring build artifacts remain local.

---

## 📊 Terminal Execution Result

Below is the verification of the DNA matching engine passing the confidential similarity tests:
![Terminal Screenshot](./scs.png)
---

## 🤝 Contribution

Developed for the Arcium Developer RTG - Encrypted DNA Matching Track.
**Protecting the blueprint of life with Confidential Computing.**
