# Ethereum: transaction signatures for externally owned accounts

**Component:** `account-signatures` · **Reviewed:** 2026-12-08

## 1. Introduction

PQC Ledger is designed to work offline without asking for a wallet address. A developer reading its report could mistake a statement about Ethereum’s signing rules for a finding about their own wallet. This research entry asks: **what can the report say about an account signature when it has never seen the account?** The scope is transaction authorization by a standard externally owned account (EOA), an account controlled by a private key. Validator voting and other ways of authorizing transactions are outside this entry.

## 2. Findings from the protocol documents

**What a signature reveals.** A standard EOA uses the Elliptic Curve Digital Signature Algorithm (ECDSA) on the secp256k1 curve to authorize a transaction. Its address is derived from a hash of the public key. The address alone does not disclose the key, but the signed transaction contains enough information to recover the **public** key. That distinction matters: recovering a public key is ordinary protocol behavior. Forging a new signature would require overcoming the security of the signing scheme. A sufficiently capable quantum computer could derive the private key from an exposed public key; this is a future threat, not evidence of a compromised wallet (Ethereum.org, 2026).

**What might change.** Ethereum Improvement Proposal 8141 describes a transaction format that would let accounts define their own validation rules. This could allow an account to use a post-quantum signature. The reviewed specification is marked *Draft*. It supports a claim about a candidate design, not a claim that a wallet has adopted it or retired its old signing key (Buterin et al., 2026).

## 3. Recommendation for the report

**Proposed wording:** “A signed EOA transaction exposes the sender’s public key. Whether a particular account has exposed its key is unknown to PQC Ledger.”

A single “exposed” label would be quicker to read, but it would give the same verdict for an account that had sent a transaction and one for which the reader supplied no history. Reporting only the algorithm name would avoid that mistake but leave the reader unable to tell *when* exposure happens. The proposed wording gives the condition and states what the app cannot observe. Looking up an address was excluded because it would change the offline scope; even a complete onchain history would not settle whether a key had been shared elsewhere.

**Decision owner and check.** The project maintainer has not yet confirmed this wording with readers. Before adding it to the proposed `assess` command, ask a reviewer to identify (1) which key becomes public and (2) whether the report inspected a wallet. The wording passes if the answers are “the public key” and “no.” If a future version accepts a signed transaction, it could report what that specific artifact reveals; a wallet-wide verdict would still need separate evidence.

## References

Buterin, V., lightclient, Lange, F., Weiss, Y., Forshtat, A., Tirosh, D., Nacson, S., Chiang, D., Wahrstätter, T., Vlachakis, S., & Thiery, T. (2026). [*EIP-8141: Frame transaction* (draft)][frames]. Ethereum Improvement Proposals.

Ethereum.org. (2026). [*Post-quantum cryptography on Ethereum* (“Account signatures: ECDSA”)][accounts].

[accounts]: https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md
[frames]: https://github.com/ethereum/EIPs/blob/d44d2fd4d748a6b5620529e377349d865e9fc7f0/EIPS/eip-8141.md
