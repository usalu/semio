# PDF signing readiness

The active Signatures panel verifies existing signatures; the Sign a Copy path remains unmounted. Its signing dependency is behind an off-by-default feature, and the action, dialog, panel entry, command rosters, dispatch and fault handling are absent from the editor. The detached signing source references an original-file helper and fault variants that are not present in the current panel. Its held-password helper has no caller, so the two-stage dialog and file-picker flow has no established way to transfer custody.

The prototype performs full-file loading, decoding and signing synchronously, with no reported progress or cancellation. It promises a local, one-use password and a signed copy of the saved input; these statements need to be established by the actual command, secret custody, archive readiness and cancellation lifecycles, as well as a browser test. The current feature must therefore stay unavailable until the integration is complete and verified. Certificate identity and trust must remain distinct from cryptographic integrity; the existing panel reports identity as unverified when no trust anchors are configured.

The feature-gated signature crate includes a normal PDF signing interoperability case with an independently generated PKCS#12 fixture and OpenSSL CMS verification. A narrow, single-worker repository Cargo run was queued for that case; result will be recorded here. This checks file interoperability, not certificate trust or full browser integration. No signing code or cryptographic parameters were changed.

## Integration route

1. Declare the localized Sign a Copy action and dialog only for the editor; keep the viewer read-only. Restrict the first supported version to the existing signed-copy behavior and state that certificate trust and revocation are not established.
2. Convert the password and key-file inputs to operation-bound local custody handles at command ingress, before any retained command is produced. Check that the selected source remains private, that cancellation and picker refusal retire both handles, and that no password or key-file witness enters history, effects, snapshots, persisted files, or diagnostics. The existing protection-password registered-app test demonstrates the needed history checks; the media picker alone is insufficient evidence because its normal completion produces artifact mutations.
3. Bind the work to the current document and revision. Digest and read the retained original in bounded turns, refuse changed or unsupported inputs, report progress, and retire all retained resources on cancellation. Invoke the existing signing operation only after admission to an explicitly bounded stage; its underlying operation has no continuation API, so cancellation cannot interrupt that stage.
4. Exercise the real dialog, file-picker continuation, cancellation, changed-document refusal and downloaded PDF in English and German. Check the resulting PDF with a separate PDF signature validator and its CMS content with OpenSSL; distinguish successful integrity verification from trust.

The current PKCS#12 parser accepts input-dependent work up to its existing configured cap and exposes only a synchronous interface. A file-size bound alone does not bound elapsed work to an interactive turn. The implementation therefore needs a supported resumable operation or a demonstrably bounded admission policy before the signing action can truthfully meet the required progress and cancellation behavior.

## Isolated custody preparation

A feature-gated, not-yet-connected signing custody owner now bounds pending inputs to four, passwords to 4096 bytes and key files to 256 KiB. A document, revision and operation bind a pending password; only that owner can attach one key file and take the complete pair once. Cancellation and retirement drop either an incomplete or complete input, and input buffers are wiped on drop. It is not a public action or a claim that the file-picker route is private.

The schema and scenario fixture live in the signature module signing-custody folder with Rust tests. The independent JS reference model in signing-custody-oracle.ts passed its Ajv fixture validation and expected outcomes. Rust compilation and the OpenSSL interoperability case have not run: the single-core Cargo request was cancelled while waiting for admission at the coordinator’s request; the direct light rustc route also requested a large Cargo grant and was cancelled. A standalone Rust harness is retained as signing-custody-test.rs for a later bounded check.

The custody owner includes an operation generation as well as document, revision and operation ID. The mismatch tests first attach a key and then check that a different owner, revision or generation cannot take it. A single-use numeric handle can be carried through a picker continuation, but grants no access without the exact owner.

Source changes: feature-gated module registration in the signature crate; the signing-custody Rust module, schema, fixture and Rust test; and ticket-local oracle and standalone test harness. No editor manifest, public action, picker or global transport was changed.
