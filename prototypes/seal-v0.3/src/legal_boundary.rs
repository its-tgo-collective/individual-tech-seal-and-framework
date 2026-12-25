// SPDX-License-Identifier: LicenseRef-ITS-Public-License-1.2.0
//! Legal & ethical boundary of the .seal trap mechanics.
//!
//! CORE PRINCIPLE:
//!   A .seal container is the creator's property. The creator may place
//!   decoys, canaries, watermarks, or corrupted content inside their own
//!   container. Unauthorized extraction is the attacker's illegal act;
//!   the trap only ensures the attacker's yield is worthless and traceable.
//!
//!   No trap class may:
//!     - damage the attacker's infrastructure, data, or devices,
//!     - cause harm to end users who receive the attacker's model output,
//!     - attack unrelated systems, networks, or people,
//!     - be triggered without an attested unauthorized act against the seal,
//!     - fire without the quorum required by its class.

#[derive(Debug, Clone, Copy)]
pub enum LegalEnvelope {
    DecoyOnly,
    DecoyWithTripwire,
    ResearchPreferenceShift,
    ResearchEmbeddingPerturb,
}

pub const REQUIRED_SAFEGUARDS: &[&str] = &[
    "attacker_acted_without_authorization",
    "decoy_replaces_real_payload_only_for_unauthorized_access",
    "attestation_logged_with_responder_signature",
    "quorum_verified_for_non_detection_classes",
    "no_damage_to_attacker_infrastructure",
    "no_harm_to_third_party_end_users",
    "reversible_if_legitimate_use_is_proven",
];

pub const AUDIT_NOTE: &str =
    "Trap fired only in response to attested unauthorized extraction. \
     The attacker received a decoy; no external system was attacked. \
     Attestation is rebuttable; Counter-Quorum path available.";
