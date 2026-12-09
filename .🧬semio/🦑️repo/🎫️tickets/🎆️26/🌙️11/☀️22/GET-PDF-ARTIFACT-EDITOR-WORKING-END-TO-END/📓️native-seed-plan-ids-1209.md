# Native Seed Plan Identities — 2026-12-09

Installer cut `3e5b4f234173` failed because retained-clone cursor macros called `NativeSeedTemplate::fields` without the new stable identity. By the live audit, a peer had already corrected scalar, string and tuple macro call sites, and another peer corrected both snapshot byte-plan constructors.

The remaining production consumers in ordered-map clone, projection array and clone, record key-frame, sealed shared receiver, record machine, enum receiver, option receiver and sequence receiver now provide descriptive stable plan identities. Shared and record receivers use different identities for subset and full writers. No writer, size quote, or storage lifecycle changed.

The ticket's `seed-plan-identity-check.py` failed on the original sources and passed after the changes. A read-only repo-wide scan found no remaining direct `NativeSeedTemplate::fields` or `::new` calls lacking an identity after concurrent updates. This is a source-level check, not a Rust compilation; the current installer retry is the compiler validation. The storage-template fixture is being updated by the contract worker to validate same-plan and different-plan behavior across profiles.
