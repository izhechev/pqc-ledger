# PQC Ledger

[![Tests](https://github.com/izhechev/pqc-ledger/workflows/Tests/badge.svg)](https://github.com/izhechev/pqc-ledger/actions/workflows/test.yml)
[![Pages](https://github.com/izhechev/pqc-ledger/workflows/Deploy%20to%20GitHub%20Pages/badge.svg)](https://github.com/izhechev/pqc-ledger/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/izhechev/pqc-ledger)](https://github.com/izhechev/pqc-ledger/releases)

PQC Ledger is an early-stage Rust project exploring how altcoin ecosystems could prepare for quantum computing. The goal is to help explain cryptographic risks and possible migration approaches.

**Current status:** The project contains a local source-code scanner inherited from PQC Compass and an offline `assess ethereum --format json` command for one curated Ethereum profile. Coin-specific assessments and migration proposals are not implemented yet for other networks. The scanner does not analyze wallets or blockchains, and cannot fix or upgrade a cryptocurrency.

## Current capabilities

- Scan supported source files for selected RSA, elliptic-curve and Diffie–Hellman API patterns.
- Generate an HTML report with source locations, evidence and suggested review steps.
- Run locally without uploading source code or requiring external dependencies.
- Run an offline Ethereum assessment that writes a cited JSON snapshot of account signatures, validator signatures and blob commitments.

Findings are review leads, not confirmed vulnerabilities. An empty report does not mean a project is quantum-safe.

## Quick start

Install [Rust](https://www.rust-lang.org/tools/install), then:

```sh
git clone https://github.com/izhechev/pqc-ledger.git
cd pqc-ledger
cargo run -- scan ./examples/demo --format html > report.html
cargo run -- assess ethereum --format json > assessment.json
```

Open `report.html` in a browser. For your own project:

View the assessment in a browser (no install):

[Live viewer](https://izhechev.github.io/pqc-ledger/)  -  paste `assessment.json` or load the bundled example.


```sh
cargo run -- scan "/path/to/project" --format html > report.html
```

The reports are written to standard output; diagnostics go to standard error. Avoid redirecting output to an existing file you want to keep: your shell will overwrite it. The assessment is an offline, cited snapshot, not a wallet or network audit.

## Scanner scope and limitations

The scanner uses simple, case-insensitive line patterns for selected APIs in Python, JavaScript/TypeScript, Java, Go and Rust. For Python's `cryptography` library, this includes Ed25519 and X25519 private-key generation. See `src/main.rs` for the complete rule list.

These patterns are **not parsers**. They can match comments or examples and miss aliases, multiline calls, other libraries, runtime settings, certificates or cryptography in dependencies. Review your architecture, data lifetimes and vendor guidance before migrating.

The scanner reads only supported source files, skips symlinks and common generated/dependency directories, and skips files over 1 MiB or invalid UTF-8. Skipped files and scan errors are counted in the report. It never sends data over the network. **Reports contain source snippets and paths**; treat them as potentially sensitive.

## Planned direction

- Research the signature schemes used by individual cryptocurrencies.
- Explain quantum-related risks and possible migration considerations for each ecosystem.
- Present proposals for human review; protocol changes would require the affected network's own implementation and adoption.

## Project documentation

- [Project plan](docs/PROJECT_PLAN.md)
- [Design proposal and diagrams](docs/DESIGN.md)
- [Research notes and sources](docs/RESEARCH.md)

## Development

GitHub Actions runs the tests on every push and pull request.

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Context: [NIST post-quantum cryptography](https://csrc.nist.gov/projects/post-quantum-cryptography) and [CISA quantum readiness](https://www.cisa.gov/topics/risk-management/quantum).
