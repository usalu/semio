# glTF standalone lock reconciliation

The governed offline generate-lockfile waited for a 512 MB tool query behind capacity and was cancelled before admission, exit 130. The lock was reconciled with exact local package records from the current Remodel lock, with source-manifest edges checked against the limits diagnostics and each newly introduced package dependency uniquely present in the glTF lock. The write checked the original bytes before replacement.

The structural before/after comparison found three added local package records: semio-os-channel-presence, semio-os-store-document-mounted-pack and semio-os-store-snapshot-receiving. Ten direct manifest-required edges were added to channel, codec-registry, document, initialization-runtime and media-artifact. One stale model-snapshot self edge and two stale model-schema edges were removed; the latter two were exposed by the subsequent whole-workspace limits check. No package was removed and existing package identities and checksums were unchanged.

repo limits --json against glTF/Cargo.toml reports zero over and zero near after reconciliation. The final SHA-256 is 7eaaac3831090e664a40b7a5cf4579bd9a926f2ae0de6511e5d1acac6a6a6124. This is a structural reconciliation, not a Cargo --locked resolution or compile pass. No unrelated manifests or product source files were edited.
