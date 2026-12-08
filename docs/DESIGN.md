# PQC Ledger  -  design proposal

**Status:** implemented for the curated Ethereum snapshot · **Date:** 8 December 2026

**Related:** [Project plan](PROJECT_PLAN.md) · [Research](RESEARCH.md)

## 1. Context and design goals

The current Rust program scans local source files and writes a heuristic HTML report. It has no knowledge of particular coins. This design adds a separate **offline, evidence-backed ecosystem assessment** without implying that source-code matches prove anything about a live blockchain.

The MVP provides one Ethereum profile and JSON output. It is a static, reviewed snapshot of selected components, not a live chain analysis. Solana is a later profile; a graphical interface, network requests and wallet inspection are outside MVP.

### Principles

1. **Component-specific:** account authorization, consensus and data availability are distinct.
2. **Evidence-first:** cite sources, show review date and identify unknowns.
3. **No invented certainty:** no predictions of Q-Day, safety certificates or investment advice.
4. **Offline by default:** no RPC, accounts, addresses, private keys or seed phrases.
5. **Preserve current behavior:** `scan` remains a separate command with existing limitations.

## 2. Proposed architecture

GitHub renders the Mermaid diagrams below directly in Markdown.

```mermaid
flowchart LR
    User["Developer or researcher"] --> CLI["Rust CLI"]
    CLI -->|existing scan| Scanner["Source scanner"]
    Scanner --> HTML["Existing HTML report"]
    CLI -->|proposed assess| Assessment["Assessment builder"]
    Profiles["Bundled reviewed profiles"] --> Assessment
    Assessment --> JSON["JSON report"]
    JSON --> User
```

All boxes are local. The assessment path and profiles are **proposed**; the offline assessment path for the curated Ethereum profile is implemented, and only the existing scanner and its HTML report were shipped before it.

| Part | MVP responsibility | Status |
| --- | --- | --- |
| CLI | Route `scan` and the proposed `assess`; validate arguments. | `scan` exists; `assess ethereum --format json` exists; profile expansion planned. |
| Curated profiles | Store Ethereum component facts, citations, dates, unknowns and migration candidates. | Planned. |
| Assessment builder | Validate a profile and construct a stable, scoped report. | Planned. |
| JSON renderer | Serialize the report to stdout; diagnostics to stderr. | Planned. |
| Source scanner | Continue existing file scanning and HTML reporting. | Existing; separate from coin assessment. |

Start with a small set of Rust types and bundled profile data. Use `serde`/`serde_json` only if needed for reliable JSON serialization; dependency selection is an implementation decision, not an installed feature. No database or web server is needed for MVP.

## 3. User flow

```mermaid
sequenceDiagram
    actor User
    participant CLI
    participant Builder as Assessment builder
    participant Data as Bundled profiles
    User->>CLI: assess ethereum --format json
    CLI->>Data: Look up ethereum
    Data-->>CLI: Reviewed profile or not found
    alt Supported and valid
        CLI->>Builder: Build assessment from profile
        Builder-->>CLI: Findings, sources, unknowns
        CLI-->>User: JSON on stdout
    else Unsupported or invalid
        CLI-->>User: Error on stderr and nonzero exit
    end
```

**Available commands:**

```sh
pqc-ledger assess ethereum --format json
pqc-ledger scan ./examples/demo --format html
```

The first writes the offline Ethereum JSON assessment; the second writes the HTML scan report. The tool writes to stdout rather than choosing or overwriting a file. Shell redirection can still overwrite an existing destination.

## 4. Evidence and output model

One profile contains a stable network ID, profile version, `reviewed_on` date, components, observations, candidate approaches and sources. Each observation or candidate must reference at least one source ID and describe its scope. Component status must be explicit; absence of evidence is `unknown`, not `safe`.

Illustrative JSON shape, not a real generated report:

```json
{
  "schema_version": 1,
  "network": "ethereum",
  "profile_version": "example",
  "reviewed_on": "2026-12-08",
  "disclaimer": "Offline ecosystem snapshot; not a wallet audit or safety guarantee.",
  "components": [
    {
      "id": "account-signatures",
      "role": "Transaction authorization for standard accounts",
      "primitive": "ECDSA over secp256k1",
      "observation": "A sufficiently capable quantum computer could recover keys from exposed public-key material.",
      "source_ids": ["eth-pq"],
      "unknowns": ["Exposure of any particular account is not assessed."],
      "candidate_approaches": [
        {
          "name": "Signature agility",
          "status": "draft",
          "limitations": "Requires protocol and wallet support; the transition is not automatic.",
          "source_ids": ["eth-eip-8141"]
        }
      ]
    }
  ],
  "sources": [
    {
      "id": "eth-pq",
      "title": "Post-quantum cryptography on Ethereum",
      "url": "https://ethereum.org/roadmap/security/quantum-resistance/"
    },
    {
      "id": "eth-eip-8141",
      "title": "EIP-8141: Frame Transaction",
      "url": "https://eips.ethereum.org/EIPS/eip-8141"
    }
  ]
}
```

This is one example component, **not** the full Ethereum profile. MVP must also address validator signatures and data availability, and explicitly list omitted areas. Proposal statuses should distinguish `draft`, `deployed`, and `unknown`; use `deployed` only with evidence for the specified network and version. The review date is copied from the profile, not the execution clock, so identical inputs and profile versions can yield identical output. Each report must warn that the snapshot may be stale.

## 5. Failure behavior and trust boundaries

| Situation | Proposed behavior |
| --- | --- |
| Unsupported network or format | Error on stderr; exit nonzero; no report. |
| Profile lacks required evidence or has broken source references | Treat as invalid; error and do not render a misleading assessment. |
| Component is known but a detail is unknown | Include the component and label the detail unknown. |
| Profile date is old | Show its review date and snapshot warning; no live-status claim. |
| User provides a wallet address, private key or seed phrase | Not a supported input; do not request, store or process it. |
| HTML is added later | Escape all text; allow only validated HTTPS source links; never insert source material as executable markup. |

No source links are fetched during assessment. Updating bundled research is a manual, reviewed change. URLs are external references, not instructions or trusted runtime data.

## 6. Testing and quality

- Unit tests for profile validation, source-ID references, unknowns and proposal-status handling.
- CLI tests for supported and unsupported networks, malformed options, exit status and stdout/stderr separation.
- Snapshot or structured tests for schema and deterministic output, including all three MVP components.
- Test that no claim or migration candidate lacks provenance, and that a draft is never displayed as deployed.
- Regression-test the existing `scan` command, including HTML escaping.
- Check fixture content for secrets; run tests offline in CI.
- Request independent cryptography and protocol review before using reports for high-stakes decisions.

## 7. Design decisions still open

1. Whether profiles should be Rust constants or bundled data files; prefer the simplest validated representation.
2. What minimum evidence and review process are needed before adding a second network.
3. Whether future HTML should share a renderer with the existing scanner without conflating their report types.
4. Whether profile freshness should eventually be checked automatically; MVP only displays its review date and snapshot warning.
5. How to describe migration options without implying that a draft is deployed or that any option fits every user.
