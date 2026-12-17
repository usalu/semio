# Qualified Whole-Node Restore Clone

The isolated draft is in `🗑️generated/restore-whole-clone/clone.rs`. It forwards qualified restore nodes into the framework's actual `RetainedFieldCursor<XmlNode>`; quotes selected work, bytes and item count; forwards separate advance and take reply types; and exposes recovery and paid closure. It requires the caller to retain the qualification until the cursor has retired and to retire any taken output separately.

This is an unverified draft, not an integrated or completed feature. The existing qualification fixture replaces the retained-clone kernel, so it cannot establish native behavior. A compile attempt using existing `generated/il` dependencies failed because the framework and XML rlib entries are dangling symlinks. No lifecycle, failure, cancellation, ownership accounting or third-party oracle test has passed for this draft. In particular, qualified-key binding across caller turns and close routing need a native integration test and review before use. The original qualification must remain live throughout clone and closure, and the caller must retain pending original reply and invocation state through recovery.

Native contracts distinguish `OriginalRetirementFailure` on advance and close from `ValueError` on take. The actual field cursor must transfer the owned node through `take`; output readiness alone does not transfer it. Cancellation requires begin-close and continued paid closure, including original birth or control when demanded, until terminal empty. No product files were changed.

## Extracted Transfer Fixture

Three tests pass in `🗑️generated/restore-whole-clone/transfer-fixture.rs`. The two field transfer methods and `forward_original_value_reply` are exact excerpts from the native framework. The fixture models child, source, effect, reply and XML types; it is not a native integration test. It checks foreign source refusal, an insufficient grant, transfer followed by pending reply recovery without repeating the handoff, output remaining in a closing child before take, and pending/success/error reply conversion. It does not check original close, paid allocation/release accounting, actual XmlNode clone behavior, qualification provenance, or compilation of the candidate. `verify.py` checks the excerpts against current framework source before rerunning the tests.

## Paid Adapter Model

`🗑️generated/restore-whole-clone/paid-adapter.rs` is an isolated source-bound driver candidate. It pays the native embedded field birth work, binds the full authorization key and source identity, narrows each child grant to its selected frontier, retains an invocation route, and accumulates its marker receipt over repeated pending callbacks. It passes a modeled-framework test for two pending callbacks, recovery, mismatched key refusal and candidate handoff. The modeled field cursor, reply scope, effect and candidate are doubles. It has not been compiled with the native framework or actual publication candidate. The caller must separately fund and carry qualification projection receipts through pending callbacks. Paid driver slot release and full native close/cancellation are not implemented; do not integrate as complete.

## Projected Receipts and Terminal Release

The isolated driver now calls `RestoreQualification::project` before advancing and carries its progress into the original reply. It narrows the subsequent grant by the projection quote. A modeled test executes four projections over one pending invocation, including a recovery with only enough budget to retain the projection; the native child double is invoked exactly three times, while the final receipt includes all four projection and route-marker receipts. The test also exercises underfunded and funded native terminal-witness release, followed by underfunded and funded driver-slot release.

The qualification, effect, cursor, reply scope, witness and publication candidate in this test are modeled, not actual compiled framework components. The witness test does not execute full native cancellation and closure. Native compilation, real qualification-to-cursor lifecycle, error-path receipt preservation, and integration with the publication candidate remain unverified. In particular, a producer error after qualification projection needs native fault-injection coverage before the draft can be relied on.

## Native Framework Metadata Probe

A live framework metadata closure was found in the repository's `qf3ff80/prototype` cache lane. `🗑️generated/restore-whole-clone/verify-native.py` validates the four missing filename aliases against the metadata's internal crate identities and hashes, adds both metadata and proc-macro search directories, and typechecks `paid-adapter.rs` against the real framework metadata. The probe passes with the installed nightly compiler. It uses `u64` as a modeled XML node and models the qualification and candidate contracts; it does not link or execute native code, validate cached source hashes against the current tree, or prove XML behavior. The typecheck revealed and corrected three modeled import mismatches. Existing five fixture tests still pass. The transfer fixture independently compares its copied take, recovery and typed reply forwarding methods to the current source.

The same cache can also link a minimal native test when both the matching `.rmeta` and `.rlib` are supplied as repeated `--extern semio_framework_value=...` arguments, and matching rlib aliases are added to the ticket lookup. The real framework field cursor's embedded-birth quote test passed. This smoke does not drive native allocation, cancellation or XML cloning.

## Native Work and XML Clone Smoke

`🗑️generated/restore-whole-clone/run-work-smoke.py` mounts the repository's actual EffectBank, FixtureSource and allocator-observation sources against the cached native framework. It checks the complete extracted XmlAttr and XmlNode declarations and derive attributes against the current XML snapshot source, then runs two linked tests. They admit a real scalar or XML tree, drive `RetainedFieldCursor` with original Work, transfer through typed `take`, retire the cursor and source, and retire the taken XML tree through `RetainedCloneClose`. The XML includes an attribute and nested element, text, CDATA, comment and processing instruction. Both tests pass. The output binary and helper rlib are temporary.

The XML declaration is the exact current source excerpt compiled in the fixture, not the XML package artifact. The smoke does not exercise XLSX qualification, the paid adapter or Store publication. Cached framework artifact content has not been verified against current source hashes, and the fixture does not inject pending or fault callbacks into native producers.

## Native Typed XML Diff Retirement

The native smoke also extracts and verifies the current declarations and derives for the XML diff types used by the staged child modification. It creates a real `Vec<XmlChildModified>` holding a nested `XmlNodeDiff::Replace`, transfers the original vector allocation into the actual `FactoryVectorRetirement`, and retires it using the actual owned-value factory, finite Work bank and `OriginalEffectAuthority`. It asserts the vector pointer and capacity, terminal custody, and exact released bytes against the original vector/tree heap plus any retirement allocations. The test passes. An initial direct Work-only close failed because the factory requires an original invocation; wrapping each close in the original effect authority resolved the failure.

This is an isolated native XML staged-row test. It does not construct an outer `XlsxDiff`, invoke the Store publication close seam, or validate the cache against current framework source hashes.

## Native XML Field Cancellation Cuts

The linked native suite now covers cancellation of `RetainedFieldCursor<XmlNode>` at two cuts: a virgin cursor before its own source admission, and immediately after its first admitted source capture. For each cut it checks the actual close-start quote, refusal under an empty grant without changing the quote or starting close, funded close-start through the original effect and Work, then successive actual close quotes and bound or unbound close replies until terminal. It closes the separately admitted fixture Source afterward. All four native tests pass.

This establishes the field cursor cuts in isolation. It does not cover the parent Store's staged cursor lifecycle, a producer left pending, or all possible later partial-clone cuts.

## Native Decision Output Boundary Probe

The staged `store-array-restore-publication/decision-output.rs` typechecks against cached real framework metadata and the exact current XML node declarations and derives. Minimal publication and candidate stubs match the consumed boundary signatures. No native field-cursor API mismatch was found.

The linked `🗑️generated/restore-whole-clone/run-decision-native.py` test also constructs the staged decision output, funds its close-start marker, and drives the real XML field cursor's virgin unbound close through real Work and OriginalEffectAuthority to terminal. The test passes and removes the binary and test-helper rlib. Candidate and publication are uncalled stubs; this does not prove output construction is paid, source-bound or pending/fault cuts, or publication retirement.

## Native Semantic Diagnostic Dependencies

All three requested Framework diagnostic/mutation/message crates have compatible metadata and rlibs in the `qf3ff80/prototype` cache lane. Their selected stable metadata hashes use the same Framework value closure as the earlier probes. `🗑️generated/restore-whole-clone/verify-diagnostic-native.py` validates all three artifact identities and hashes, then compiles, links and runs a test that calls the real diagnostic start quote and references the real mutation message and ledger types. No additional ticket aliases were needed.

This confirms a native dependency closure only. It does not construct, publish, cancel or retire a diagnostic. Cached sources have not been compared by hash to the live tree.

## Native Refusal Candidate Typecheck

The exact staged `store-array-refusal/refusal.rs` was typechecked against the compatible real Framework value, retained replication, diagnostic, mutation, and message metadata. The first run failed at line 90 because `ValueError` does not implement `From<OriginalRetirementFailure>`. The native failure type exposes `into_value_error()`, which carries its retained progress. The candidate owner was informed; no candidate changes were made here. The exact candidate probe is `🗑️generated/restore-whole-clone/verify-refusal-native.py`. This is metadata typechecking, not a linked behavior test.

## Native Decision Output Bound Cancellation

The linked staged decision-output suite now also admits an actual XML source into its real field cursor, stops immediately after the first capture, and verifies that the original source authenticates while a separately admitted XML source is refused. It then funds the decision close marker and drives the decision's actual source-bound close quotes and replies through real Work and OriginalEffectAuthority to terminal, followed by both fixture Sources. The virgin and bound decision tests both pass.

The rejection is a direct field-cursor source-authentication check. Candidate and publication remain uncalled stubs; the test does not yet prove a forged source supplied at each later decision-close phase, pending recovery, or paid output construction.

## Native Restore Decision Refusal Join

`🗑️generated/restore-whole-clone/run-restore-decision-native.py` compiles the staged exact restore decision and actual ArrayRefusal against the cached native Framework. Its linked test presets the qualification stub to Exterior and MissingGroup in turn, then drives each real refusal through original Work and EffectAuthority. It checks an underfunded no-op and unchanged quote, the exact message/code/target, one-time transfer, paid retirement of the resulting real diagnostic ledger, and terminal decision and Source cleanup. Both reasons pass.

The prelude and qualification are explicit stubs, and snapshot/mutation are `u64` aliases. The test does not execute XLSX qualification, mismatch detection, success projection, or pending recovery. The cached Framework closure has not been compared by source hash to the live tree.

## Checked Array Draft Candidate

The separate `🗑️generated/store-array-draft-mismatch/array-draft.rs` stages a typed checked projection for invalid bounds, restore-with-cells and a forward cell-count mismatch. Both original and checked projection now share the same internal quote/header and validation code. The checked quote prices two source projections and the checked result header; mismatch settles after the first projection and header inspection without projecting the worksheet address. A wrong mutation variant remains an invariant error. The original projection retains its existing quote and translates checked refusals into its original error channel for the current staged callers.

Eight modeled tests pass, including insufficient copy/work, repeated attempts, typed reasons, valid source identity, original callers and wrong-variant refusal. The method is synchronous; repeated underfunded attempts are not a pending callback recovery proof. The candidate also typechecks against real Framework metadata with XLSX declarations stubbed. Integration into the prelude and mapping the three reasons into the refusal adapter remain with the parent.

The checked draft additionally passes a linked `run-native-work.py` test against actual native Framework projection, Source and Work. For each of the three mismatches it verifies an underfunded no-op, then the typed refusal and its 14 units of actual Work, and retires the source. Its XLSX-shaped types and bounds validator are modeled, and no pending asynchronous recovery is involved.

## Extracted XLSX Draft Boundary and Native Ingress

The checked draft's linked Work test now checks extracted current `XlsxWorksheetAddress`, `ArrayCellValue`, `XlsxCellValue` and `ReplaceArrayCells` fields and the actual bounds validator/constants against source before running. It exercises zero, reversed and out-of-range boundaries, restore-with-cells, short count, valid maximum corner and valid restore. The `MutationLeaf` derive and attribute are removed from the leaf, and the outer mutation enum is modeled. It passes with genuine Framework Source and Work.

The linked ingress fixture uses the exact staged ingress and actual native refusal with a pre-set stale prelude and qualification stubs. Two tests pass: one transfers and retires the emitted stale diagnostic, the other leaves it untaken and drives its retirement through ingress. Both verify the prelude stub closes once after refusal cleanup. They do not prove actual stale discovery, prelude allocation custody or qualification behavior.

## Native Joined Restore Candidate and Decision Output

The linked `run-joined-restore-native.py` test compiles the exact staged candidate and decision-output sources with the real Framework and exact XmlNode declaration. It clones a nested XML source under real Work, confirms a foreign XML source cannot birth the candidate and incurs zero Work, verifies an underfunded take leaves the candidate empty, then funds the actual candidate capture and drives decision-output close through cursor and captured-tree retirement to terminal. Both fixture Sources retire. The test passes.

Qualification/key are assembled by the fixture and the publication, XLSX snapshot and XLSX part boundaries are stubs. The test does not execute worksheet qualification, the paid clone-driver adapter, frame publication, or pending/fault recovery.

## Native Joined Path and Candidate Close

The linked `run-joined-path-native.py` test uses the exact staged path-aware decision output and actual candidate with real Framework, Work and exact XML declarations. A single tuple Source supplies projected String path and XmlNode loans under one issuer. It captures the path cursor at its first admission cut, clones the XML source, rejects a foreign XML candidate source and underfunded take, captures the funded native clone, then drives the path-aware output close and both fixture Sources to terminal. The test passes.

Qualification/key are assembled by the fixture, and publication/XLSX boundaries are uncalled stubs. The test does not clone or publish the path output, fund the output-owner birth, or exercise pending/fault recovery.

The joined path test was subsequently extended beyond the first admission cut: the actual String field cursor completes cloning, an underfunded typed take leaves no output, and a funded take yields exactly `xl/worksheets/sheet1.xml`. Actual `RetainedCloneClose` retires the taken String under original Work, with released bytes equal to its retained capacity plus retirement allocations. The test passes together with candidate capture and output cleanup. The String is retired locally; it is not framed into publication.


## Native frame probe

`🗑️generated/restore-whole-clone/run-frame-native.py` dynamically mounts the unchanged staged `frame_demand`, `frame`, and `locate` against actual Framework Work and source-parity-checked XML node and inner diff declarations. The linked test passes for a one-byte-underfunded no-op and a paid 18-work frame; it checks the part key and located replacement.

The outer XmlDiff and XlsxDiff declarations, proof and authorization check, and Store boundary are modeled. Their layouts and the numerical frame quote therefore do not establish production accounting. The whole publication owner and Store reply wiring were not tested by this probe. No cached compiled XML, XLSX base model, or stdio contract artifact was found in the inspected build lanes; the actual XLSX diff depends on the stdio list-delta macro and OpcDiff closure.


### Source-extracted frame declaration closure

The later run of `run-frame-native.py` supersedes the modeled outer diff declarations described above. It extracts the current XmlDiff, XML document/declaration closure, XlsxDiff and XML part declarations, OpcDiff, its row and patch closure, and the five groups of list-delta wire struct bodies directly from their macro source, with invocation parameters substituted. It also executes the actual `single_xml_part_document` implementation. Under the native Framework Work fixture, the underfunded and successful frame test passes.

The fixture removes serialization and derive attributes and recompiles the declarations locally; Rust layout is not guaranteed identical across separately compiled crates. It exercises data declarations, not the list-delta algebra or serialization. Authorization/proof and the Store boundary remain stubs, so the complete publication owner and Store reply wiring remain unproven by this test.


### Worksheet address native cursor

`🗑️generated/restore-whole-clone/run-address-native.py` extracts the live `XlsxWorksheetAddress` declaration and adds `RetainedClone` to its derives in the fixture. The real Framework cursor clones the strings and node path, returns the exact typed address, closes its bound source, and retires the taken value under native Work. A same-length 16-byte revision replacement preserves its string pointer and capacity. The linked test passes.

The current address declaration does not itself derive `RetainedClone`, and no such implementation appears in its source file. Accordingly this fixture demonstrates the proposed derive, not successful compilation of the unchanged production address in `RetainedFieldCursor`. It does not exercise the staged inverse owner or prove payment of the revision mutation.


### Inverse payload capture native probe

`🗑️generated/restore-whole-clone/run-inverse-capture-native.py` mounts the exact staged capture module with real Framework, source-extracted XML and worksheet address (fixture adds the missing `RetainedClone` derive), and a modeled inverse frame and XlsxDiff. The fixture is designed to capture and compare both owned clones, close both returned native cursors and retire the captured values.

The first compile identified a moved-error borrow in the staged capture, which was subsequently fixed. The native cache was reclaimed before a follow-up compile and execution: no Framework rmeta or rlib remained in the inspected build cache. Consequently the two-clone runtime test has not passed and the fixed candidate has not been rechecked. The earlier mismatch report concerned an obsolete inverse-frame path; the current frame was not linked by this fixture.


### Native artifacts and typed equality

A read-only non-dangling search after reclamation found no `libsemio_framework_value-*.rlib` or `.rmeta` in the ticket tree, `.cache/b/r`, `~/.cargo`, or `~/.codex`. No rebuild was attempted.

Source inspection shows that current XmlNode and XmlAttr derive `RetainedEquality`. `semio_framework_value_equality::retained_equality::RetainedEqualityOwner<XmlNode>` supports two source-bound retained references, paid birth and demand/work/item quotes, typed advance and recovery producing `RetainedEqualityStep { equal: Option<bool>, progress }`, and paid close with original-control handback. It binds sources in separate paid steps; recovery requires the original invocation and identical source identities, body and maximum. The Store boundary must preserve the bool, progress, and pending route, and close the owner and bindings. This is source-level API research, not a compiled or executed no-op implementation.


### Staged restore equality seam

`🗑️generated/store-array-restore-equality/equality.rs` stages paid owner birth, source-bound quote, typed equality advance and recovery, and paid terminal release around the actual `RetainedEqualityOwner<XmlNode>` API. The caller must retain the quote while an original action is pending, preserve the typed equality receipt and drive the native owner close and original-control handback before release. It is not yet joined to the Store decision lifecycle.

`run-model.py` compiles this exact seam against a small modeled native API. Two tests pass for unpaid birth, two paid bindings, pending and foreign recovery rejection, true and false typed results, and close-before-release. This is modeled contract evidence only: the native dependency artifacts were reclaimed, and the test does not execute the real equality engine, original Work, or Store.


### Staged empty Store decision

The equality candidate now receives a paid typed equality result, records the owner identity, requires that same owner to be terminal and paid-released, and only then constructs `RetainedMutationDecision::Admitted(XlsxDiff::default(), Vec::new())` for a true result. Source inspection confirms the retained decision has no distinct no-change variant, and the XLSX diff algebra considers both absent fields empty. Three modeled tests pass, including underfunded receipt retention, foreign owner rejection, pending recovery and true/false outcomes.

The test models owner closure; it does not execute the real close engine, Store preflight, inverse or publication. The owner must remain at a stable address, and the typed equality receipt must be delivered exclusively by its original reply authority: its public value is constructible, so this seam alone cannot authenticate its origin. Failure replies require the parent to forward the original failure rather than call the success-receipt method. Full Store behavior for empty admission remains unverified.
