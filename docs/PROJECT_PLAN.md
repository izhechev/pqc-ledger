# PQC Ledger  -  project plan

**Status:** proposal; implementation status updated 8 December 2026

**Related:** [Design](DESIGN.md) · [Research](RESEARCH.md)

## 1. Goal

Build a local, evidence-backed tool that helps developers and researchers understand quantum-related cryptographic exposure in cryptocurrency ecosystems and examine possible migration approaches.

PQC Ledger will **not** make a blockchain quantum-resistant, inspect someone's funds, predict a quantum-computing deadline, or recommend investments. A network's maintainers and community must evaluate, implement and adopt any protocol change.

### Who it is for

- **Primary:** developers and security-minded learners studying a specific network.
- **Secondary:** reviewers who need a reproducible, cited starting point for migration discussions.

### Current baseline

The repository already contains a Rust CLI, an HTML source-code scanner, sample source files and automated tests. The scanner uses heuristic line patterns; it is **not** a coin or wallet assessment. This plan preserves `scan` and adds the proposed `assess` command alongside it.

## 2. MVP

The first coin-specific release will support **one curated Ethereum profile**, with separate entries for account signatures, validator signatures and data-availability commitments. Ethereum is a first example, not a claim that all altcoins work the same way.

The user can request a profile by name and receive a JSON report containing:

1. The network and component being discussed.
2. The observed primitive, its role and the conditions of the threat.
3. Sources, review date and what remains unknown.
4. A clearly labeled *candidate* migration approach, its constraints and its status.
5. A disclaimer that the report is not a live, account-specific security assessment.

The report must not reduce the whole network to a numerical score or a “safe/unsafe” badge.

**Outside MVP:** wallet connection, addresses, seed phrases, signing, transactions, live chain/RPC data, automatic migrations, AI-generated security verdicts, investment analysis and claims of complete protocol coverage. A Solana profile and browser-based interface are later options, not current capabilities.

## 3. Milestones

Estimates are **rough solo-developer working days**, not deadlines. They exclude external cryptographic review and will change with the chosen design.

| Milestone | Deliverable | Acceptance criteria | Estimate |
| --- | --- | --- | --- |
| M0  -  Research and boundaries | These documents; decide initial scope. | Goals, threat model, constraints and open questions documented. | 1–2 days |
| M1  -  Evidence model | Typed Rust structures and one curated Ethereum profile. | Every substantive claim has a source, component, review date and explicit unknowns; no key or address fields. | 2–3 days |
| M2  -  Offline assessment | `assess ethereum --format json`; existing `scan` remains available. | Known profile produces valid JSON; unknown profile and invalid options fail clearly; no network calls. | 2–3 days |
| M3  -  Report quality | Stable schema, examples, disclaimer and clear candidate status. | Same inputs and profile produce the same output; unknowns and unverified proposals never become “safe” claims. | 2–3 days |
| M4  -  Test and review | Tests, documentation and independent review. | CI passes; test cases cover all components, unsupported inputs and missing evidence; request an independent cryptographic review before positioning the app as a decision tool. | 2–4 days plus review |
| Later  -  Expansion | Solana profile, HTML presentation or more networks. | Only after source review, profile-specific tests and confirmed user need. | Not estimated |

The MVP is M1–M4. M0 is this documentation, not an implemented assessment feature. M1 (typed evidence records), M2 (offline assessment) and M3 (candidate approaches) are implemented for the curated Ethereum profile as of 8 December 2026; M4 covers final tests, documentation and independent review.

## 4. MVP acceptance checklist

- [ ] An Ethereum assessment distinguishes accounts, consensus and data availability.
- [ ] Each material finding links to at least one appropriate primary source and shows the profile review date.
- [ ] A draft proposal is labeled **draft**, not deployed or endorsed.
- [ ] A missing or uncertain fact is marked **unknown**, never inferred as safe.
- [ ] The report explains that it is an ecosystem-level, offline snapshot, not a wallet or network audit.
- [ ] The CLI returns a nonzero exit code for unsupported profiles and malformed arguments.
- [ ] The existing `scan` command and its tests continue to work.
- [ ] Tests run with `cargo test --locked`; CI remains green.
- [ ] README distinguishes implemented behavior from the roadmap.

## 5. Risks and decisions

| Risk | Mitigation | Release gate |
| --- | --- | --- |
| Protocol changes make a profile stale. | Keep source links and review dates in the profile; display a snapshot warning in every report. | Review sources before each release; no claim of live status. |
| A proposal is mistaken for a deployed fix. | Separate observations from candidate approaches and record proposal status. | Test draft and unknown cases. |
| A user treats a report as advice for their holdings. | Never request addresses or secrets; explicitly state the assessment is not personal advice. | Disclaimer visible in every output. |
| Evidence or HTML is malicious. | Treat profile text and paths as untrusted; escape HTML and validate links before rendering. | Escaping and invalid-link tests. |
| Project scope expands before the first profile works. | One network, offline JSON and no scoring in MVP. | Defer UI, additional networks and live integrations. |
| Consensus details are misrepresented. | Use primary sources, track unknowns and seek expert review. | Do not claim an audited or production-safe assessment. |

## 6. Immediate next step

Define the Rust evidence/profile structures and a reviewed Ethereum fixture. Do not implement cryptographic primitives or ask for wallet data.
