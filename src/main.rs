use std::env;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pqc_ledger::ethereum_assessment_json;

const MAX_FILE_SIZE: u64 = 1024 * 1024;
const SOURCE_EXTENSIONS: &[&str] = &["py", "js", "mjs", "cjs", "ts", "java", "go", "rs"];
const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target", ".venv", "venv", "vendor"];

struct Rule {
    pattern: &'static str,
    category: &'static str,
    explanation: &'static str,
    action: &'static str,
}

// shortcut: line-based indicators miss aliases and multiline calls; use language parsers
// when broader coverage or stronger confidence is needed.
const RULES: &[Rule] = &[
    Rule {
        pattern: "rsa.generate_private_key(",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "rsa.generate(",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "rsaprivatekey::new(",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "generatekeypairsync(\"rsa\"",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "generatekeypair(\"rsa\"",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "keypairgenerator.getinstance(\"rsa\")",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "rsa.generatekey(",
        category: "RSA",
        explanation: "RSA public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Identify how this key is used; plan a migration to a suitable post-quantum signature or key-establishment scheme.",
    },
    Rule {
        pattern: "ec.generate_private_key(",
        category: "Elliptic curve",
        explanation: "Elliptic-curve public-key operations are vulnerable to a sufficiently capable quantum computer.",
        action: "Determine whether this key signs or establishes secrets; evaluate the appropriate post-quantum replacement.",
    },
    Rule {
        pattern: "ed25519privatekey.generate(",
        category: "Ed25519",
        explanation: "Ed25519 signatures are vulnerable to a sufficiently capable quantum computer.",
        action: "Inventory signing and verification dependencies; evaluate post-quantum signatures.",
    },
    Rule {
        pattern: "x25519privatekey.generate(",
        category: "X25519",
        explanation: "X25519 key agreement is vulnerable to a sufficiently capable quantum computer.",
        action: "Assess the secrecy lifetime of protected data and plan post-quantum key establishment.",
    },
    Rule {
        pattern: "ecdsa.generatekey(",
        category: "Elliptic curve",
        explanation: "Elliptic-curve signatures are vulnerable to a sufficiently capable quantum computer.",
        action: "Inventory signature verification and signing dependencies; evaluate post-quantum signatures.",
    },
    Rule {
        pattern: "ec.ecdh(",
        category: "Elliptic curve",
        explanation: "Elliptic-curve key agreement is vulnerable to a sufficiently capable quantum computer.",
        action: "Assess the secrecy lifetime of protected data and plan post-quantum key establishment.",
    },
    Rule {
        pattern: "createecdh(",
        category: "Elliptic curve",
        explanation: "Elliptic-curve key agreement is vulnerable to a sufficiently capable quantum computer.",
        action: "Assess the secrecy lifetime of protected data and plan post-quantum key establishment.",
    },
    Rule {
        pattern: "dh.generate_parameters(",
        category: "Diffie–Hellman",
        explanation: "Diffie–Hellman key agreement is vulnerable to a sufficiently capable quantum computer.",
        action: "Assess the secrecy lifetime of protected data and plan post-quantum key establishment.",
    },
    Rule {
        pattern: "creatediffiehellman(",
        category: "Diffie–Hellman",
        explanation: "Diffie–Hellman key agreement is vulnerable to a sufficiently capable quantum computer.",
        action: "Assess the secrecy lifetime of protected data and plan post-quantum key establishment.",
    },
];

struct Finding {
    path: PathBuf,
    line: usize,
    evidence: String,
    rule: &'static Rule,
}

#[derive(Default)]
struct Scan {
    files_scanned: usize,
    skipped_files: usize,
    skipped_directories: usize,
    errors: Vec<String>,
    findings: Vec<Finding>,
}

fn scan_file(path: &Path, relative: &Path, scan: &mut Scan) -> io::Result<()> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_SIZE {
        scan.skipped_files += 1;
        return Ok(());
    }
    let Ok(content) = String::from_utf8(bytes) else {
        scan.skipped_files += 1;
        return Ok(());
    };
    scan.files_scanned += 1;
    for (index, line) in content.lines().enumerate() {
        let normalized: String = line
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| {
                if c == '\'' {
                    '"'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        for rule in RULES {
            if normalized.contains(rule.pattern) {
                scan.findings.push(Finding {
                    path: relative.to_path_buf(),
                    line: index + 1,
                    evidence: line.trim().to_string(),
                    rule,
                });
            }
        }
    }
    Ok(())
}

fn visit(path: &Path, root: &Path, scan: &mut Scan) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            scan.errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    if metadata.file_type().is_symlink() {
        scan.skipped_files += 1;
    } else if metadata.is_dir() {
        if path != root
            && path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| SKIP_DIRS.contains(&name))
        {
            scan.skipped_directories += 1;
            return;
        }
        match fs::read_dir(path) {
            Ok(entries) => {
                let mut paths = Vec::new();
                for entry in entries {
                    match entry {
                        Ok(entry) => paths.push(entry.path()),
                        Err(error) => scan.errors.push(format!("{}: {error}", path.display())),
                    }
                }
                paths.sort();
                for child in paths {
                    visit(&child, root, scan);
                }
            }
            Err(error) => scan.errors.push(format!("{}: {error}", path.display())),
        }
    } else if metadata.is_file()
        && path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| SOURCE_EXTENSIONS.contains(&ext))
    {
        let relative = path.strip_prefix(root).unwrap_or(path);
        if let Err(error) = scan_file(path, relative, scan) {
            scan.errors.push(format!("{}: {error}", path.display()));
        }
    }
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

fn report(root: &Path, scan: &Scan) -> String {
    let mut html = format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>PQC Ledger · Scan report</title>
<style>
:root{{color-scheme:light;--paper:#f4f2eb;--ink:#1f2925;--muted:#53625a;--line:#b8c0b4;--accent:#a34429}}
*{{box-sizing:border-box}}
body{{margin:0;background:var(--paper);color:var(--ink);font:16px/1.6 system-ui,-apple-system,sans-serif}}
main{{max-width:1160px;margin:auto;padding:0 36px}}
a{{color:inherit;text-underline-offset:3px}}a:hover{{color:var(--accent)}}
code,pre,.label,.tag,.number,.masthead,.stat span{{font-family:ui-monospace,SFMono-Regular,Consolas,monospace}}
.masthead{{display:flex;justify-content:space-between;gap:20px;padding:22px 0;border-bottom:2px solid var(--ink);font-size:12px;font-weight:700;letter-spacing:.08em;text-transform:uppercase}}
.brand{{display:flex;align-items:center;gap:10px}}.mark{{width:17px;height:17px;border:1px solid var(--accent);position:relative;transform:rotate(45deg)}}.mark:after{{content:"";position:absolute;inset:4px;background:var(--accent)}}
.masthead span:last-child{{color:var(--muted);font-weight:400}}
.hero{{display:grid;grid-template-columns:minmax(0,1fr) minmax(230px,340px);gap:50px;padding:72px 0 54px}}
.label,.tag{{font-size:12px;letter-spacing:.06em;text-transform:uppercase}}
.label{{color:var(--muted)}}.hero .label{{color:var(--accent)}}
h1,h2,h3,p{{margin:0}}h1{{font:normal clamp(3.4rem,7vw,5.8rem)/.98 Georgia,serif;letter-spacing:-.045em;margin:22px 0 24px}}
.intro{{max-width:540px;color:var(--muted);font-size:17px}}.scope{{align-self:end;border-top:1px solid var(--ink);padding-top:16px;min-width:0}}
.scope p{{margin-top:10px;color:var(--ink);overflow-wrap:anywhere}}.scope code{{font-size:14px}}
.stats{{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));border-top:2px solid var(--ink);border-bottom:1px solid var(--ink)}}
.stat{{padding:22px 16px 24px 0;min-width:0}}.stat+ .stat{{border-left:1px solid var(--line);padding-left:20px}}
.stat strong{{display:block;font:normal 2.4rem/1 Georgia,serif}}.stat:first-child strong{{color:var(--accent)}}.stat span{{display:block;margin-top:12px;color:var(--muted);font-size:12px;line-height:1.4}}
.note{{display:grid;grid-template-columns:180px 1fr;gap:24px;padding:26px 0;border-bottom:1px solid var(--line)}}.note strong{{font-size:14px}}.note p{{max-width:760px;color:var(--muted);font-size:14px}}
.section-title{{display:flex;justify-content:space-between;align-items:baseline;gap:20px;padding:58px 0 20px;border-bottom:2px solid var(--ink)}}
h2{{font:normal 2.2rem/1.1 Georgia,serif;letter-spacing:-.02em}}.section-title .label{{text-align:right}}
.finding{{display:grid;grid-template-columns:180px minmax(0,1fr);gap:24px;padding:30px 0 34px;border-bottom:1px solid var(--line)}}
.number{{color:var(--accent);font-size:13px}}.tag{{display:block;color:var(--muted);margin-top:7px}}
.finding h3{{font:normal 1.8rem/1.2 Georgia,serif}}.location{{color:var(--muted);font-size:13px;overflow-wrap:anywhere;margin-top:5px}}
pre{{overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;background:#e6e9df;border-left:2px solid #778b79;margin:20px 0;padding:16px 18px;font-size:13px;line-height:1.6;color:var(--ink)}}
.finding p{{max-width:760px;color:var(--muted);margin-top:10px;font-size:15px}}.finding p strong{{color:var(--ink)}}
.empty{{padding:28px 0;color:var(--muted)}}.errors{{margin:36px 0}}.errors p{{margin:12px 0;color:var(--muted)}}.errors li{{overflow-wrap:anywhere}}
footer{{display:flex;justify-content:space-between;gap:20px;border-top:2px solid var(--ink);margin-top:65px;padding:22px 0 40px;color:var(--muted);font-size:13px}}footer p{{max-width:520px}}
@media(max-width:720px){{main{{padding:0 22px}}.hero{{grid-template-columns:1fr;gap:32px;padding:52px 0 38px}}.stats{{grid-template-columns:repeat(2,minmax(0,1fr))}}.stat{{padding:16px 0;border-bottom:1px solid var(--line)}}.stat+ .stat{{padding-left:16px}}.stat:nth-child(odd){{border-left:0;padding-left:0}}.stat:nth-last-child(-n+1){{border-bottom:0}}.note,.finding{{grid-template-columns:1fr;gap:12px}}.section-title{{padding-top:44px}}footer{{flex-direction:column}}}}
@media print{{body{{background:white}}main{{max-width:none}}.hero{{padding:30px 0}}.finding{{break-inside:avoid}}a{{text-decoration:none}}}}
</style></head><body><main>
<header class="masthead"><span class="brand"><span class="mark" aria-hidden="true"></span>PQC Ledger</span><span>Local scan / Report</span></header>
<section class="hero"><div><div class="label">Post-quantum readiness</div>
<h1>Cryptography<br>inventory.</h1>
<p class="intro">A first-pass inventory of selected public-key cryptography indicators. These are review leads, not confirmed vulnerabilities or a complete assessment.</p></div>
<div class="scope"><div class="label">Scan scope</div><p><code>{}</code></p></div></section>
<div class="stats"><div class="stat"><strong>{}</strong><span>review leads</span></div><div class="stat"><strong>{}</strong><span>source files scanned</span></div><div class="stat"><strong>{}</strong><span>files skipped</span></div><div class="stat"><strong>{}</strong><span>directories skipped</span></div><div class="stat"><strong>{}</strong><span>scan errors</span></div></div>
<aside class="note"><strong>About this scan</strong><p>Coverage is limited. Pattern matches can include comments or examples and miss other implementations. Skipped files include symlinks, files over 1 MiB and non-UTF-8 files; common dependency directories are excluded. Source snippets may contain sensitive information.</p></aside>
<div class="section-title"><h2>Review leads</h2><span class="label">Pattern matches / verify manually</span></div>
"#,
        escape(&root.display().to_string()),
        scan.findings.len(),
        scan.files_scanned,
        scan.skipped_files,
        scan.skipped_directories,
        scan.errors.len()
    );

    if scan.findings.is_empty() {
        html.push_str("<p class=\"empty\">No matching indicators found. This does not mean the scanned project is quantum-safe.</p>\n");
    }
    for (index, finding) in scan.findings.iter().enumerate() {
        html.push_str(&format!(r#"<article class="finding"><div><div class="number">{:02}</div><span class="tag">Needs review</span></div><div><h3>{}</h3><div class="location"><code>{}:{}</code></div><pre><code>{}</code></pre><p>{}</p><p><strong>Next step:</strong> {}</p></div></article>
"#, index + 1, escape(finding.rule.category), escape(&finding.path.display().to_string()), finding.line, escape(&finding.evidence), escape(finding.rule.explanation), escape(finding.rule.action)));
    }
    if !scan.errors.is_empty() {
        html.push_str("<section class=\"errors\"><h2>Scan errors</h2><p>These paths could not be inspected; coverage is incomplete.</p><ul>");
        for error in &scan.errors {
            html.push_str(&format!("<li><code>{}</code></li>", escape(error)));
        }
        html.push_str("</ul></section>");
    }
    html.push_str(r#"<footer><p>Local report · No source code is uploaded.</p><p>Further reading: <a href="https://csrc.nist.gov/projects/post-quantum-cryptography">NIST PQC</a> &nbsp; / &nbsp; <a href="https://www.cisa.gov/topics/risk-management/quantum">CISA quantum readiness</a></p></footer>
</main></body></html>
"#);
    html
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] || args.as_slice() == ["-h"] {
        println!("PQC Ledger\n\nUsage: pqc-ledger scan <directory> [--format html]\npqc-ledger assess ethereum --format json\n\nWrites an HTML report or an offline JSON assessment to stdout. Scan results are heuristic, not a security audit; assessments cite reviewed sources and are not safety guarantees.");
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("assess") {
        if args.len() != 4 || args[2] != "--format" || args[3] != "json" || args[1] != "ethereum" {
            return Err("Usage: pqc-ledger assess ethereum --format json".into());
        }
        io::stdout()
            .write_all(ethereum_assessment_json().as_bytes())
            .and_then(|_| io::stdout().flush())
            .map_err(|error| format!("could not write report: {error}"))?;
        return Ok(());
    }
    if args.len() < 2
        || args[0] != "scan"
        || (args.len() != 2 && !(args.len() == 4 && args[2] == "--format" && args[3] == "html"))
    {
        return Err("Usage: pqc-ledger scan <directory> [--format html]".into());
    }
    let root = Path::new(&args[1]);
    let metadata =
        fs::symlink_metadata(root).map_err(|error| format!("{}: {error}", root.display()))?;
    if !metadata.is_dir() {
        return Err(format!(
            "{}: expected a directory (not a symlink)",
            root.display()
        ));
    }
    let mut scan = Scan::default();
    visit(root, root, &mut scan);
    io::stdout()
        .lock()
        .write_all(report(root, &scan).as_bytes())
        .map_err(|error| format!("could not write report: {error}"))?;
    if !scan.errors.is_empty() {
        return Err(format!(
            "scan incomplete: {} error(s); see report",
            scan.errors.len()
        ));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("pqc-ledger: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_untrusted_report_content() {
        assert_eq!(
            escape("<script a='x'>&\""),
            "&lt;script a=&#39;x&#39;&gt;&amp;&quot;"
        );
    }

    #[test]
    fn demo_finds_expected_lines() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/demo");
        let mut scan = Scan::default();
        visit(&root, &root, &mut scan);
        assert!(scan.errors.is_empty());
        assert_eq!(scan.files_scanned, 2);
        assert_eq!(scan.findings.len(), 3);
        assert!(scan
            .findings
            .iter()
            .any(|finding| finding.path == Path::new("app.py")
                && finding.line == 3
                && finding.rule.category == "RSA"));
        assert!(scan
            .findings
            .iter()
            .any(|finding| finding.path == Path::new("server.js") && finding.line == 2));
    }

    #[test]
    fn report_escapes_finding_evidence_and_warns_on_empty_results() {
        let mut scan = Scan::default();
        assert!(report(Path::new("."), &scan).contains("does not mean"));
        scan.findings.push(Finding {
            path: PathBuf::from("<file>.py"),
            line: 1,
            evidence: "<script>".into(),
            rule: &RULES[0],
        });
        let html = report(Path::new("."), &scan);
        assert!(html.contains("&lt;file&gt;.py:1"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn report_preserves_coverage_and_escaped_errors() {
        let scan = Scan {
            skipped_files: 2,
            skipped_directories: 3,
            errors: vec!["<denied>".into()],
            ..Scan::default()
        };
        let html = report(Path::new("<root>"), &scan);
        assert!(html.contains("&lt;root&gt;"));
        assert!(html.contains("<strong>2</strong><span>files skipped</span>"));
        assert!(html.contains("<strong>3</strong><span>directories skipped</span>"));
        assert!(html.contains("<strong>1</strong><span>scan errors</span>"));
        assert!(html.contains("&lt;denied&gt;"));
        assert!(html.contains("coverage is incomplete"));
    }
}
