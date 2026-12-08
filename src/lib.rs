pub mod pqc;

#[derive(Debug)]
pub struct CandidateApproach {
    pub name: &'static str,
    pub status: &'static str,
    pub limitations: &'static str,
    pub source_url: &'static str,
}

/// A sourced observation about a protocol component in a reviewed, offline snapshot.
#[derive(Debug)]
pub struct ComponentEvidence {
    pub component: &'static str,
    pub primitive: &'static str,
    pub role: &'static str,
    pub observation: &'static str,
    pub unknown: &'static str,
    pub source_url: &'static str,
    pub reviewed_on: &'static str,
    pub candidates: &'static [CandidateApproach],
}

pub const ETHEREUM_ACCOUNT_SIGNATURES: ComponentEvidence = ComponentEvidence {
    component: "account-signatures",
    primitive: "ECDSA over secp256k1",
    role: "Authorize transactions from standard Ethereum externally owned accounts.",
    observation: "Sending a signed transaction exposes the sender's public key onchain.",
    unknown: "Whether a particular account has exposed its public key.",
    source_url: "https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md",
    reviewed_on: "2026-12-08",
    candidates: &[CandidateApproach {
        name: "Signature agility",
        status: "draft",
        limitations: "Requires protocol and wallet support; the transition is not automatic.",
        source_url: "https://eips.ethereum.org/EIPS/eip-8141",
    }],
};

pub const ETHEREUM_VALIDATOR_SIGNATURES: ComponentEvidence = ComponentEvidence {
    component: "validator-signatures",
    primitive: "BLS",
    role: "Sign validator votes in Ethereum's proof-of-stake consensus.",
    observation: "Signatures from multiple validators can be combined into one aggregate signature.",
    unknown: "Whether a particular validator signed a given vote.",
    source_url: "https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md",
    reviewed_on: "2026-12-08",
    candidates: &[CandidateApproach {
        name: "leanXMSS migration",
        status: "research",
        limitations: "Hash-based signatures are larger than BLS; aggregation via leanVM must be validated.",
        source_url: "https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md",
    }],
};

pub const ETHEREUM_BLOB_COMMITMENTS: ComponentEvidence = ComponentEvidence {
    component: "blob-commitments",
    primitive: "KZG polynomial commitment",
    role: "Commit to the contents of an Ethereum transaction blob.",
    observation: "A KZG proof lets a verifier check that a supplied blob matches its commitment.",
    unknown: "Whether a particular blob is currently available to download.",
    source_url: "https://eips.ethereum.org/EIPS/eip-4844#networking",
    reviewed_on: "2026-12-08",
    candidates: &[CandidateApproach {
        name: "Alternative commitments",
        status: "research",
        limitations:
            "Alternative commitment schemes are being researched; deployment status is unknown.",
        source_url: "https://eips.ethereum.org/EIPS/eip-4844",
    }],
};

pub const ETHEREUM_PROFILE_VERSION: &str = "0.1";
pub const ETHEREUM_DISCLAIMER: &str =
    "Offline ecosystem snapshot; not a wallet audit or safety guarantee.";
pub const ETHEREUM_OMITTED_AREAS: &[&str] = &[
    "Application-layer proof systems outside the curated profile.",
    "Wallet inspection, addresses, keys and live chain data.",
    "Protocol changes; the profile reports research status only.",
];

fn component_json(evidence: &ComponentEvidence) -> String {
    let mut candidates = String::from("[");
    for (index, candidate) in evidence.candidates.iter().enumerate() {
        if index > 0 {
            candidates.push(',');
        }
        candidates.push_str(&format!(
            r#"
{{
                "name": "{name}",
                "status": "{status}",
                "limitations": "{limitations}",
                "source_url": "{source_url}"
            }}"#,
            name = candidate.name,
            status = candidate.status,
            limitations = candidate.limitations,
            source_url = candidate.source_url,
        ));
    }
    candidates.push(']');
    format!(
        r#"
{{
        "id": "{id}",
        "primitive": "{primitive}",
        "role": "{role}",
        "observation": "{observation}",
        "unknown": "{unknown}",
        "source_url": "{source_url}",
        "reviewed_on": "{reviewed_on}",
        "candidate_approaches": {candidates}
    }}"#,
        id = evidence.component,
        primitive = evidence.primitive,
        role = evidence.role,
        observation = evidence.observation,
        unknown = evidence.unknown,
        source_url = evidence.source_url,
        reviewed_on = evidence.reviewed_on,
        candidates = candidates,
    )
}

pub fn ethereum_assessment_json() -> String {
    let components = format!(
        r#"[
    {},
    {},
    {}
]"#,
        component_json(&ETHEREUM_ACCOUNT_SIGNATURES),
        component_json(&ETHEREUM_VALIDATOR_SIGNATURES),
        component_json(&ETHEREUM_BLOB_COMMITMENTS),
    );
    let mut omitted_areas = String::from("[");
    for (index, area) in ETHEREUM_OMITTED_AREAS.iter().enumerate() {
        if index > 0 {
            omitted_areas.push(',');
        }
        omitted_areas.push_str(&format!(r#""{area}""#, area = area));
    }
    omitted_areas.push(']');
    format!(
        r#"
{{
    "schema_version": 1,
    "network": "ethereum",
    "profile_version": "{profile_version}",
    "reviewed_on": "{reviewed_on}",
    "disclaimer": "{disclaimer}",
    "components": {components},
    "omitted_areas": {omitted_areas}
}}
"#,
        profile_version = ETHEREUM_PROFILE_VERSION,
        reviewed_on = ETHEREUM_ACCOUNT_SIGNATURES.reviewed_on,
        disclaimer = ETHEREUM_DISCLAIMER,
        components = components,
        omitted_areas = omitted_areas,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ethereum_evidence_records_carry_sources_and_unknowns() {
        for evidence in [
            ETHEREUM_ACCOUNT_SIGNATURES,
            ETHEREUM_VALIDATOR_SIGNATURES,
            ETHEREUM_BLOB_COMMITMENTS,
        ] {
            assert!(!evidence.source_url.is_empty());
            assert!(!evidence.component.is_empty());
            assert!(!evidence.primitive.is_empty());
            assert!(!evidence.unknown.is_empty());
            assert!(!evidence.reviewed_on.is_empty());
        }
    }
}
