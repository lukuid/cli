// SPDX-License-Identifier: Apache-2.0
use std::path::PathBuf;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "lukuid-cli",
    version,
    about = "Open, verify, and browse .luku forensic evidence archives"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Print a high-level summary of a .luku archive.
    Info {
        /// Path to the .luku archive.
        path: PathBuf,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Open a UI to interactively view records and attachments.
    Open {
        /// Path to the .luku archive.
        path: PathBuf,
    },
    /// Verify a .luku archive using the Rust SDK verification pipeline.
    Verify {
        /// Path to the .luku archive.
        path: PathBuf,
        /// Allow records without trusted roots. Useful for local fixtures.
        #[arg(long)]
        allow_untrusted_roots: bool,
        /// Skip certificate time-bound checks.
        #[arg(long)]
        skip_certificate_temporal_checks: bool,
        /// Fail if any batch of records were separated because of a gap, defined by policy in manifest of .luku file (if set).
        #[arg(long)]
        require_continuity: bool,
        /// Trusted root fingerprints for external identity verification.
        #[arg(long)]
        trusted_external_fingerprint: Vec<String>,
        /// LukuID PKI trust profile the device chains must belong to. Overrides the
        /// LUKUID_TRUST_PROFILE environment variable; defaults to prod.
        #[arg(long, value_parser = ["prod", "test", "dev"])]
        trust_profile: Option<String>,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Run the SDK self-test to verify the local cryptographic environment before verifying.
        #[arg(long)]
        test: bool,
    },
    /// Run the SDK self-test to verify the local cryptographic environment (KAT/NIST checks).
    Test {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Browse archive contents by block and record.
    Browse {
        /// Path to the .luku archive.
        path: PathBuf,
        /// Select a block by zero-based block index.
        #[arg(long)]
        block: Option<usize>,
        /// Select a record by zero-based index within the chosen block.
        #[arg(long)]
        record: Option<usize>,
        /// Include full payloads and nested objects in record detail output.
        #[arg(long)]
        show_payload: bool,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Create a new .luku archive (placeholder).
    Export {
        /// Path to the source directory or file.
        path: PathBuf,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Talk to LukuID hardware devices (placeholder).
    Device {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed_trust_profile(args: &[&str]) -> Result<Option<String>, clap::Error> {
        match Cli::try_parse_from(args)?.command {
            Commands::Verify { trust_profile, .. } => Ok(trust_profile),
            other => panic!("expected verify, got {other:?}"),
        }
    }

    #[test]
    fn verify_accepts_known_trust_profiles() {
        for profile in ["prod", "test", "dev"] {
            let parsed = parsed_trust_profile(&["lukuid-cli", "verify", "--trust-profile", profile, "a.luku"])
                .expect("known profile parses");
            assert_eq!(parsed.as_deref(), Some(profile));
        }
    }

    #[test]
    fn verify_trust_profile_is_optional() {
        let parsed = parsed_trust_profile(&["lukuid-cli", "verify", "a.luku"]).expect("parses");
        assert_eq!(parsed, None);
    }

    #[test]
    fn verify_rejects_unknown_trust_profile() {
        // The SDK maps any unrecognised profile to production; reject typos up front.
        for profile in ["production", "staging", "TEST", ""] {
            assert!(parsed_trust_profile(&["lukuid-cli", "verify", "--trust-profile", profile, "a.luku"]).is_err());
        }
    }
}
