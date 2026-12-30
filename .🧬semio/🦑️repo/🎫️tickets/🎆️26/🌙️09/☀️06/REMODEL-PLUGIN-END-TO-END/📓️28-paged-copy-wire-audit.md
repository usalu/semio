# Paged memberless archive Copy: wire and admission audit

## Implemented and verified

The native folder archive ingress has an explicit `BeginCopy` wire action (tag 6 in SEMIOL1I, not command tag 52). Its body uses the existing seal, donor document label and schema fields; the zero-activation/lifetime Begin rule and reply correlation apply equally. The runtime lifetime receiver unconditionally refuses BeginCopy, so the new wire does not claim or enable product support. Existing restore behavior is unchanged. The native renderer's restore unit-test match explicitly refuses the new action.

The shared request/reply fixture exercises distinct action correlation. The TypeScript Bun wire suite passes 3 tests and 47 assertions, including invalid activation, empty donor and a mismatched reply tag. Python's independent struct oracle matches all 7 request vectors. An isolated rustc harness compiles the actual Rust wire module and verifies the neutral copy request, matching admitted receipt and invalid initial activation, with only the enclosing seal type and page-size constant mocked. The full crate and browser were not built or tested.

Files: `📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load.rs`, `📥️folder-load/🟦️.ts`, shared fixture and Rust/TS tests under `🧪️tests/📬️folder-load-wire`, reactor lifetime `📥️folder-load.rs`, and the native folder restore unit test. The ticket inputs `folder-wire-struct-oracle.py` and `folder-copy-wire-hunk.py` record independent and isolated checks.

## Required native identity ordering

The existing folder intake at reactor lifetime `📥️folder-load.rs:53–75` binds the requested document label to the current app witness, verifies that witness throughout page reception and then binds the verified pages to the label. Each operation is keyed by live instance, activation, lifetime and a nonzero sequence; cancellation transfers both unverified and verified pages into controlled retirement.

`ActiveDocumentArchiveLoad::new_paged` currently constructs Restore. The existing Copy branch in maintenance ladder `:341–369` checks source root, dialect and schema, creates `ArchiveCopyRoot` with the live destination ID and store generation, then rewrites `history.doc_id` to the destination. The paged hydration path `:389–392` subsequently compares that rewritten ID to the bound donor label. With distinct identities it necessarily refuses. Merely bypassing that check would discard the donor guarantee.

The correct ordering must compare the original decoded history's ID with the authenticated bound donor and its schema/dialect/root **before** replacing the ID. It must retain the exact donor proof, verify again that the reminted ID and generation still match the selected fresh target, and then permit hydration using that verified pair. A possible representation is the existing fixed-size `ArchiveCopyRoot` (which retains source, destination and destination generation), with an explicit bounded source identity matcher at hydration; the Restore branch must continue checking its original bound ID. The current maintenance preamble `:288–293` checks the bound live witness and destination generation while replacement is absent; the complete change must establish that protection through the publication/commit boundary, including replacement ownership and cancellation.

## Why admission remains refused

The current app hook `begin_paged_document_archive_load` takes no intent and selects Restore. Its sender does not supply or verify a fresh destination authority. `ArchiveCopyRoot::new` proves distinct nonempty bounded IDs and captures the current generation, but these checks alone do not prove that the destination was newly allocated for this copy or isolated from an existing document/tab. The native/browser host must create and authenticate that fresh destination in an independent live instance and scope all page, polling, cancellation and publication messages to the same operation. The exact creation authority and its handoff to the guest remain unproven here. A source comparison alone is therefore insufficient to activate guest acceptance.

Before activating, add a real lifecycle fixture with two distinct donor/destination IDs and fresh authority, a wrong donor ID, wrong schema/dialect, an unchanged donor tab, concurrent different instance/lifetime, stale witness/generation, member-containing input, and cancellation before and after transfer. Verify paid retirement and no partial commit, the same decoded content on success, and no mutation of the donor. Then prove the authenticated host actually sends the new action and handles operation status/cancel end to end. No Copy command size cap has been widened.

The standalone TypeScript wire module also passed strict tsc with ES2022 target.
