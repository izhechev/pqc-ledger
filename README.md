# PQC Ledger

PQC Ledger is the Rust foundation for a planned altcoin quantum-readiness app. The goal is to explore cryptographic risks and possible migration approaches, not to claim a blockchain is safe or to change its protocol.

The existing local source-code scanner is retained as a starting point. **Coin-specific analysis and migration proposals are not implemented yet.** Its findings are a first-pass inventory, not a security audit or a guarantee of quantum safety.

## Quick start

Install [Rust](https://www.rust-lang.org/tools/install), then:

```sh
git clone https://github.com/izhechev/pqc-compass.git
cd pqc-compass
cargo run -- scan ./examples/demo --format html > report.html
```

Open `report.html` in a browser. For your own project:

```sh
cargo run -- scan /path/to/project --format html > report.html
```

The report is written to standard output; diagnostics go to standard error. Avoid redirecting output to an existing file you want to keep: your shell will overwrite it.

## What stage 1 checks

Simple, case-insensitive source-line patterns for selected RSA, elliptic-curve signature/key exchange, and Diffie–Hellman APIs in Python, JavaScript/TypeScript, Java, Go, and Rust. Findings include the file, line, matched source, and a suggested review action. See `src/main.rs` for the complete rule list.

For Python's `cryptography` library, this includes Ed25519 and X25519 private-key generation.

Patterns are deliberately conservative and are **not parsers**. They can match comments or examples and miss aliases, multiline calls, other libraries, runtime settings, certificates, or cryptography in dependencies. A finding is a review indicator, not proof of a vulnerability; an empty report does not mean a project is quantum-safe. Review your architecture, data lifetimes, and vendor guidance before migrating.

The scanner reads only supported source files, skips symlinks and common generated/dependency directories, and skips files over 1 MiB or invalid UTF-8. Skipped files and scan errors are counted in the report. It never sends data over the network. **Reports contain source snippets and paths**; treat them as potentially sensitive.

## Development

GitHub Actions runs the tests on every push and pull request.

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Context: [NIST post-quantum cryptography](https://csrc.nist.gov/projects/post-quantum-cryptography) and [CISA quantum readiness](https://www.cisa.gov/topics/risk-management/quantum).
