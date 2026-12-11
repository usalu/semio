# Lane SV: serde vs value strictness drift

## Finding
The `ToValue`/`FromValue` derives read only `#[value(...)]`. The JSON schema, the serde oracle and the serde decoders read `#[serde(...)]`. Any type declaring both could disagree silently.

Scan: every `*.rs` outside `.cache`, `target` and `node_modules` that has a `#[serde(` container attribute (894 files), compared per type on `deny_unknown_fields`, `default`, `transparent`, `tag`, `content`, `rename_all` and `rename_all_fields`. Result: 46 mismatching types in the codec-derive set.

## Rule
Both derives must agree. The schema forbids unknown fields, so strict wins: `deny_unknown_fields` is added to whichever side lacked it. Casing and tagging follow the side that already pinned the wire.

## Fixed types
Value derive lacked `deny_unknown_fields` (the same regression R2b found; the decoder accepted unknown fields): Paint2dSelectionCancellation, OriginalJobSource, OriginalJobBudget, OriginalGuestExecutionBudget, OriginalGuestExecutionReceipt, OriginalJobOutcome, OriginalJobOutputChunk, DomainSelection, GuestRelayRootPolicy, GuestRelayDriverPolicy, GuestRelayOperationCaps, GuestRelayOperationRequest, GuestRelayOperationReserve, GuestRelayOperationTransit, GuestRelayOperationInfrastructure, SnapshotLimits, SnapshotGrant, SnapshotInput, SnapshotRejection, ChangeTestConfigSelection, SetTransactionCount, SetTransactionCountWithoutPreflight, SetTransactionCountAndNotify. The last four also gained `rename_all = "camelCase"`.

Serde lacked `deny_unknown_fields` (the serde decoder was laxer than the first-party one): EditorSettingsJson, SemanticTokenJson, SelectableSpanJson, ByteRangeJson, PlaceholderJson, DiagnosticJson, ArtifactDialect, PluginDocumentTarget, HostEffectOrigin, LocalDocumentSurface, DocumentMutation (test fixture), TextSpan.

Default: LocalFolderBindings and LocalCatalog got `#[serde(default)]` to match `#[value(default)]`.

Casing, a real wire difference:
- SnapshotEncoding: serde `lowercase`, the value derive emitted `Binary`/`Text`. Added `#[value(rename_all = "lowercase")]`.
- JobStep (guest-contract and persistent-local): serde `rename_all_fields = "camelCase"` was missing on the value side. Added.
- PlaybookBlockOption: added `rename_all = "camelCase"`.

Exempt: serde `SCREAMING_SNAKE_CASE`. The value derive has no such case, so the variants are renamed one by one (InvocationStatus, JobState, HandleKind, JobStatus, GatewayErrorCode, AuditDecision).

## Mechanism (the compile-time fix)
`agree_with_serde` in `🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs` reads the container `#[serde(...)]` attributes. It is called from `expand_to_value` and `expand_from_value`, and returns a spanned compile error when:
- strictness differs (`deny_unknown_fields`, `default`, `transparent`);
- tagging differs (`tag`, `content`);
- casing differs (`rename_all`, `rename_all_fields`).

A serde `rename_all` case the derive cannot apply is exempt. A type with no `#[serde]` container attribute is not checked. The retire, clone and canonical-JSON derives are not affected, because they read only `#[value(crate = ...)]`.

## Tests
`🧰️framework/🔨️modules/🌱️value/✨️derive/🧪️tests/🛡️serde-agreement/🦀️.rs` (`[[test]] serde_agreement`):
- the decoder rejects an unknown field exactly like the `serde_json` oracle (`Strict`);
- an unsupported serde case is spelled per variant;
- each drift kind (serde deny alone, value deny alone, rename_all, tag, content, default, rename_all_fields) fails `expand_from_value` and `expand_to_value` with a message naming the key;
- agreeing, exempt-case and serde-free inputs expand.

## Not covered
- `#[cfg_attr(..., serde(...))]` attributes are invisible to the guard. The test-only serde oracles on the plugin types are of this kind.
- Per-field attributes are not compared.
- Types that derive only the retire, clone or canonical-JSON derives are unguarded. Known drift there: OriginalActorInputDisposition and OriginalActorInputAdmissionReply (serde has `rename_all` and `deny_unknown_fields`, value has neither), PresentedMediaRect and PresentedMediaSlot (serde deny only). They have no value decoder.

## Verification
See the end of this file.
