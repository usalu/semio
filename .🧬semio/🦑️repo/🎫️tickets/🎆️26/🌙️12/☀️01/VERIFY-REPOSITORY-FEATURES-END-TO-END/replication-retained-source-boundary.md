# Replication Retained Source Boundary

`repo limits` reports `semio-framework-replication-retained` lib-test closure at 357,219/262,144 bytes, 95,075 bytes over. The largest production files are set-field (52,000 bytes), retained root (46,110), typed diff (44,340), and ordered diff sequence (39,571).

The directly included test modules and shared harness total 88,512 bytes: retained root 26,077; diff 22,131; diff receiving 13,293; patch 13,389; patch close demand 3,918; shared harness 7,798; and set-field birth 1,906. A shared post-projection fixture adds 7,416 bytes but is referenced by both retained and diff tests. Removing every one of these from the unit-test closure would leave at most roughly 853 bytes of headroom, subject to the source admission tool's actual shared-file accounting; a production boundary must also move to establish a useful reserve.

The root and diff test modules are coupled: the root test imports the diff test's private Projection and Diff fixtures, while the diff test directly inspects the private apply owner. Patch tests share a crate-internal work harness; the field birth test targets private functions. The current root fixtures implement the removed `decide` and `inverse` trait methods and reference the absent `RetainedMutationAdvance`; the diff fixtures implement removed `preflight` and call absent `preflight_retained_diff` rather than the current reply protocol. Thus simply relocating these modules would not preserve a compiling registered suite.

A clean solution requires first extracting stable low-level retained contracts and shared native work fixtures into a lower testable owner, migrating the affected tests to actual reply/Source/physical grant semantics, and separating a production owner such as set-field without creating a dependency cycle. Independent public tests can then be mounted as separate targets while private-state tests remain with their actual owner. This is a substantial coordinated change rather than a safe test-only move. No tests were removed, no manifests changed, and no new native build was launched.

## Production Boundary Extraction

The semantic diagnostic owner now lives in `semio-framework-replication-retained-diagnostic`, while common paid reply routing and settlement live in the existing lower retained-field owner. The original `retained::diagnostic` public path, generated patch macro route, and registered diagnostic integration test remain mounted. The extracted diagnostic package has an acyclic path-dependency closure; all 184 affected lockfiles were updated.

`repo limits` now measures 319,055/262,144 bytes for the retained lib-test, 38,164 fewer than before; the new diagnostic and lower field package report no near/over boundaries. The remaining 56,911-byte excess is in the still-mounted tests and production closure and requires the separate protocol migration described above.

The real extracted routing module typechecked against coherent cached native metadata. The complete actual diagnostic module also typechecked against that routing and its real cached dependency metadata. The full actual retained production source reached only two errors for `NativeRetirementDecodeControl::actual_work`, a method present in current live native source but absent from the older cached metadata used for this light check. All changed Rust files parsed with the repository-managed formatter. No fresh native build or test run was launched; this check does not establish a fresh production build.

## Original Work Fixture Migration

The root unit-test law `retained_mutation_all_grant_axes_refuse_before_constructor` is now in the already registered `original-work-grant` integration target. It retains all six authored grant cases and all four constructor undergrant cases, but now executes the constructor through the actual EffectBank effect with its original Work and allocation marker. The fixed-size fixture preparation makes the capacity-denial axis physically meaningful. The target's two existing reply-based binding laws now use a separately funded `transfer_reply_into` on the same authority, and post both action and transfer receipts rather than calling removed unpaid methods.

A light rustc metadata check of the complete actual test target and its harness passed against coherent cached native framework metadata. The real grant admission predicate also agreed with Python and SQLite on all six authored neutral cases. No native test was run, so runtime behavior of the migrated constructor and reply handoff remains to be verified by the coordinated native gate. The retained lib-test is now 317,917/262,144 bytes; other old root and diff fixtures remain unmigrated.

## Diff Source Identity And Cancellation Law

The registered `original-work-grant` integration target now includes an actual reply-driven diff binding test. It admits distinct equal-valued diff and projection sources, drives the real central owner through separately funded Work and reply-transfer receipts, verifies the foreign diff and then foreign original are refused once their respective bindings settle, and closes the owner through paid original cancellation before checking source values. It covers the binding prefix, not staged-child cancellation. The old diff and sequence tests remain mounted unchanged.

The complete actual integration file and harness typechecked against coherent cached native metadata. An independent SQLite check confirms the authored neutral fixture uses equal payloads with distinct row identities. Runtime execution against a fresh native build remains pending; no heavy build was launched.

## Alias Work Quote Fixture Migration

The stale root-unit law `retained_mutation_quotes_each_source_binding_at_its_alias_cost` is now covered by the registered `original_mutation_binding_waits_for_actual_work` integration test. It asserts the selected quote equals the actual original mutation alias work and exceeds one, checks zero work budget returns zero, and retains the existing short/exact-work and paid original-reply transfer/cancellation coverage. The neutral `initialQuote` fixture records the expected work and zero-budget result.

The complete actual integration target and its harness typechecked against coherent cached native metadata. The independent SQLite fixture check passed. A native execution has not run. The root lib-test closure now measures 316,940/262,144 bytes; the remaining stale root and diff laws still need migration.

## Admitted Diff Preflight Reply Law

The registered `original-work-grant` integration target now drives the actual central diff owner through its original reply authority using the two admitted rows of the existing diff corpus. The law covers a zero-item denied grant, Source bindings, separately paid reply transfers, admitted output and exact inverse authority, unchanged diff/original/post values, and paid owner/source closure. The tiny test Apply emits immediate readiness and no messages; it does not replace the old field staging, commit, or fatal-refusal coverage, all of which remains mounted unchanged.

The complete actual integration target and harness typechecked against coherent cached native metadata. SQLite agreed with all three authored fixture outcomes. This was a light typecheck and independent fixture oracle; the new native law was not executed.
