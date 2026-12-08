# PQC Ledger  -  research notes

**Reviewed:** 8 December 2026 · **Scope:** cryptocurrency authorization and related protocol components

**Related:** [Project plan](PROJECT_PLAN.md) · [Design](DESIGN.md)

## 1. Summary

A sufficiently capable, error-corrected quantum computer could threaten widely deployed public-key cryptography. This is a **future capability, not a demonstrated break of deployed cryptocurrency signatures today**. The timing is uncertain, while replacing cryptography across distributed ecosystems can take years. [1] [2]

For cryptocurrency, the immediate subject is usually **digital signatures that authorize actions**, not encryption of coins. Networks also use cryptography in consensus, commitments, proofs and communication. A change to one layer does not automatically protect the others. Ethereum and Solana provide useful contrasting starting points, but neither example supports a blanket judgment about every wallet, token or network.

## 2. What quantum computers change

| Primitive or use | Quantum concern | Interpretation for this project |
| --- | --- | --- |
| Elliptic-curve signatures, including ECDSA and Ed25519 | A sufficiently capable machine running Shor's algorithm could recover a private key from a corresponding exposed public key. | Describe authorization and exposure conditions separately; do not claim an attack exists today. [1] [3] [4] |
| Elliptic-curve pairing-based signatures and commitments | The underlying assumptions are also quantum-vulnerable. | Account signatures are not the whole network; track Ethereum BLS and KZG separately. [3] |
| Symmetric encryption and hashes | Quantum algorithms affect security margins differently; this is not the same direct break as Shor against elliptic curves. | Evaluate the primitive and use case rather than declaring all hashing broken. [1] |
| Encrypted communications | Data collected now could be decrypted later if vulnerable key establishment is broken. | “Harvest now, decrypt later” concerns confidentiality; it is distinct from forging future transaction signatures. [2] [5] |

Public-key exposure is context dependent. A hashed address can delay exposure of the underlying key in some systems, but it does not establish general quantum safety; key reuse, spending, transaction broadcasts and account type matter. For example, Bitcoin's developer guide describes revealing the public key when spending a P2PKH output. [6] This is a Bitcoin-specific example, not a rule for all altcoins.

### Hardware uncertainty

NIST's transition report says no existing cryptanalytically relevant quantum computer currently threatens the covered security levels. [1] A 2025 research preprint estimated resources for factoring RSA-2048 under explicit hardware assumptions; it is a **resource estimate**, not an actual break or an estimate for a particular coin. [7] Physical and error-corrected logical qubits are not interchangeable, and no credible exact arrival date follows from a single estimate.

## 3. Standards are building blocks, not a drop-in blockchain upgrade

NIST finalized three principal PQC standards in 2024. [8]

| Standard | Function | Relevance |
| --- | --- | --- |
| FIPS 203: ML-KEM | Key encapsulation / shared-secret establishment | Relevant to encrypted communications; **not** a replacement transaction-signature algorithm. |
| FIPS 204: ML-DSA | Digital signatures | A candidate for studying new authorization schemes; network compatibility must be designed and tested. |
| FIPS 205: SLH-DSA | Stateless hash-based digital signatures | Another candidate with different performance and size tradeoffs. |

“Post-quantum” means designed to resist known quantum attacks; it is not a proof against all future cryptanalysis or implementation failures. Standardization alone does not mean a given blockchain accepts a scheme. Migration must consider key rotation, serialization, consensus agreement, recovery, denial of service, transaction cost, wallets, custody and governance.

### Size example

The draft Ethereum proposal EIP-8164 specifies a 1,312-byte ML-DSA-44 public key and a 2,420-byte signature, versus its 65-byte ECDSA transaction signature. [9] These are **proposal-specific values**, not a claim that the proposal has been adopted. Solana's transaction documentation describes a 64-byte Ed25519 signature and a 1,232-byte legacy/v0 serialized transaction limit, with a separate v1 format documented at 4,096 bytes. [4] A 2,420-byte signature cannot simply fit inside that legacy limit. This illustrates a design constraint, **not** a recommendation to deploy ML-DSA on Solana or a complete transaction-size comparison.

## 4. Network case studies

### Ethereum  -  initial MVP profile

First component entry: [transaction signatures for externally owned accounts](profiles/ethereum-account-signatures.md).

Ethereum's own quantum-readiness overview identifies at least four areas: ECDSA transaction authorization for standard accounts, BLS validator signatures, KZG commitments and application-layer proof systems. [3] Their threat models and migration paths differ.

| Component | Observation | Candidate direction and limits |
| --- | --- | --- |
| Standard account signatures | ECDSA over secp256k1 is used for standard account transaction authorization; public-key exposure depends on account history. [3] | Signature agility / account abstraction is under development. EIP-8141 is a **draft**; it does not by itself mean every account has migrated. [10] |
| Validator signatures | BLS signatures support validator consensus and aggregation. [3] | Ethereum research considers hash-based signatures and proof-based aggregation; performance and implementation must be validated. [3] |
| Data availability | KZG commitments use pairing-based cryptography. [3] | Alternative commitments are being researched; deployment status and security assumptions must be reviewed separately. [3] |
| Application proofs | Some proof systems rely on elliptic-curve assumptions. [3] | Assess each proof system individually; this is outside the initial profile's detailed coverage. |

EIP-8164 is another **draft** proposing ML-DSA-44 native key delegation. Its page lists test cases as pending. [9] It is evidence of a possible approach - not proof of deployment, endorsement, completeness or suitability for an individual account. Ethereum's roadmap states a post-quantum goal, not a guaranteed network upgrade date. [3]

### Solana  -  future profile

The Solana Foundation's transaction documentation describes Ed25519 signatures on serialized transaction messages and distinct legacy/v0 and v1 transaction layouts. [4] That establishes one authorization mechanism, not complete coverage of Solana consensus, programs or future upgrades. Before shipping a Solana profile, independently review consensus components, proposal status, transaction formats and official migration documentation. Do not apply Ethereum's account model to Solana.

## 5. Migration approaches to compare

These are research categories, **not instructions to move assets**:

1. **Signature agility:** make the authorization mechanism replaceable. Assess protocol support, authentication rules, wallet integrations and recovery.
2. **Hybrid authorization:** require both an existing and a PQ signature where a design supports it. Security depends on the precise composition and implementation; merely accepting *either* signature does not eliminate dependence on the weaker path.
3. **New accounts or address types:** introduce new authorization rules and migrate voluntarily. Consider old and dormant funds, replay protection, transition windows and user access.
4. **Consensus and proof changes:** replace or redesign network-level mechanisms independently from account authorization. Assess bandwidth, verification, interoperability and chain-split risk.

For all candidates, distinguish a research idea, a draft specification, a tested implementation and an activated protocol change. Only the network's maintainers and participants can approve and deploy changes.

## 6. Research method and unresolved questions

- Prefer official standards and protocol specifications; link to the exact relevant page and record its review date.
- Separate current behavior from draft proposals and from our own inference.
- Review Ethereum proposal and roadmap status before each profile release; a target date is not an activated feature.
- Validate Solana's full protocol scope before adding it to the app.
- Obtain independent cryptographic and protocol review before presenting findings as decision support.
- Open questions: viable candidate signatures by network, performance/fees, key-exposure windows, dormant funds, safe migration ordering, and the meaning of a minimal useful profile.

This is a research snapshot, not financial advice, a wallet audit, a protocol security assessment or a claim that any migration is safe.

## 7. Sources

All sources were accessed on **8 December 2026**. Living documents and draft specifications can change.

1. [NIST IR 8547  -  Transition to Post-Quantum Cryptography Standards](https://csrc.nist.gov/pubs/ir/8547/final), final, October 2026; [full report](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf).
2. [CISA  -  Post-Quantum Cryptography Initiative](https://www.cisa.gov/topics/risk-management/quantum).
3. [Ethereum.org  -  Post-quantum cryptography on Ethereum](https://ethereum.org/roadmap/security/quantum-resistance/), living roadmap; dates and proposed changes are subject to change.
4. [Solana Foundation  -  Transaction structure](https://github.com/solana-foundation/solana-com/blob/main/apps/docs/content/docs/en/core/transactions/transaction-structure.mdx), living developer documentation.
5. [CISA, NSA and NIST  -  Quantum-readiness: migration to post-quantum cryptography](https://www.cisa.gov/resources-tools/resources/quantum-readiness-migration-post-quantum-cryptography).
6. [Bitcoin Developer Guide  -  Transactions](https://developer.bitcoin.org/devguide/transactions.html), P2PKH example; historical documentation, not a complete description of modern Bitcoin.
7. [Craig Gidney  -  How to factor 2048 bit RSA integers with less than a million noisy qubits](https://arxiv.org/abs/2505.15917), 2025 preprint and theoretical resource estimate.
8. [NIST  -  Approval of FIPS 203, 204 and 205](https://csrc.nist.gov/news/2024/postquantum-cryptography-fips-approved), 2024.
9. [EIP-8164  -  Native Key Delegation for EOAs](https://eips.ethereum.org/EIPS/eip-8164), **draft**, accessed 8 December 2026.
10. [EIP-8141  -  Frame Transaction](https://eips.ethereum.org/EIPS/eip-8141), **draft**, accessed 8 December 2026.

[1]: https://csrc.nist.gov/pubs/ir/8547/final
[2]: https://www.cisa.gov/topics/risk-management/quantum
[3]: https://ethereum.org/roadmap/security/quantum-resistance/
[4]: https://github.com/solana-foundation/solana-com/blob/main/apps/docs/content/docs/en/core/transactions/transaction-structure.mdx
[5]: https://www.cisa.gov/resources-tools/resources/quantum-readiness-migration-post-quantum-cryptography
[6]: https://developer.bitcoin.org/devguide/transactions.html
[7]: https://arxiv.org/abs/2505.15917
[8]: https://csrc.nist.gov/news/2024/postquantum-cryptography-fips-approved
[9]: https://eips.ethereum.org/EIPS/eip-8164
[10]: https://eips.ethereum.org/EIPS/eip-8141
