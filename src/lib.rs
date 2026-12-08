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
}

pub const ETHEREUM_ACCOUNT_SIGNATURES: ComponentEvidence = ComponentEvidence {
    component: "account-signatures",
    primitive: "ECDSA over secp256k1",
    role: "Authorize transactions from standard Ethereum externally owned accounts.",
    observation: "Sending a signed transaction exposes the sender's public key onchain.",
    unknown: "Whether a particular account has exposed its public key.",
    source_url: "https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md",
    reviewed_on: "2026-12-08",
};

pub const ETHEREUM_VALIDATOR_SIGNATURES: ComponentEvidence = ComponentEvidence {
    component: "validator-signatures",
    primitive: "BLS",
    role: "Sign validator votes in Ethereum's proof-of-stake consensus.",
    observation: "Signatures from multiple validators can be combined into one aggregate signature.",
    unknown: "Whether a particular validator signed a given vote.",
    source_url: "https://github.com/ethereum/ethereum-org-website/blob/982d37e717f5231836777136c5c945977f6bcb1a/public/content/roadmap/security/quantum-resistance/index.md",
    reviewed_on: "2026-12-08",
};

pub const ETHEREUM_BLOB_COMMITMENTS: ComponentEvidence = ComponentEvidence {
    component: "blob-commitments",
    primitive: "KZG polynomial commitment",
    role: "Commit to the contents of an Ethereum transaction blob.",
    observation: "A KZG proof lets a verifier check that a supplied blob matches its commitment.",
    unknown: "Whether a particular blob is currently available to download.",
    source_url: "https://eips.ethereum.org/EIPS/eip-4844#networking",
    reviewed_on: "2026-12-08",
};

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
