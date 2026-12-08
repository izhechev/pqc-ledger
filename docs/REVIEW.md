# Independent review request

**Status:** request, 8 December 2026 · **Related:** [Design](DESIGN.md) · [Research](RESEARCH.md)

PQC Ledger reports an offline, cited snapshot of selected Ethereum components. Before using its output as decision support, ask a reviewer with cryptography and Ethereum protocol knowledge to check the curated profile.

## Scope

- The three evidence records and their wording in `src/lib.rs`: account signatures, validator signatures, blob commitments.
- The candidate approaches and their `draft` / `research` status labels.
- The JSON assessment shape produced by `assess ethereum --format json`.
- The offline boundary: no wallets, addresses, keys or live chain data.

## Questions for the reviewer

1. Does the account-signature wording correctly state what a sent transaction exposes (the public key), and what the app cannot observe?
2. Are the validator-signature and blob-commitment statements accurate for the cited Ethereum sources and review date?
3. Is any candidate approach labeled in a way that suggests deployment, endorsement or suitability for a particular user?
4. Does any wording imply a safety verdict, wallet audit or live network status?
5. Are the sources appropriate primary references, and is the review date consistent with them?

## How to verify

```sh
cargo test --locked
cargo run -- assess ethereum --format json
```

Confirm the output is deterministic, contains sources, review date, unknowns, candidate statuses, omitted areas and the disclosure, and makes no network requests.

## Sign-off

- [ ] Reviewer confirms the account-signature wording.
- [ ] Reviewer confirms consensus and data-availability wording.
- [ ] Reviewer confirms no output reads as a safety guarantee or wallet audit.
- [ ] Findings are recorded and the profile review date is updated.
