# 🧪️ Layout mutation tests

`A` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout`, `@` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any`, `M` = `@/🧬️schema/🧬️mutations`.

## Result

All 12 failures are fixed. Full run `mutations-19`, after the last edit: **0 failed**.

| Crate | Passed |
|---|---|
| `semio-s-artifact-layout-layout-mutations` | 71 (2 unit, 68 laws, 1 structure) |
| `semio-s-artifact-layout-layout-diff` | 23 |
| `semio-s-artifact-layout-layout-model` | 2 |
| `semio-s-artifact-layout-card` | 7 |

## The two `prepare::` tests, defect by defect

Each defect hid the next one, so each test showed a new assertion after each fix. No expected number of either test was changed except the case count in row 12. All causes were in Layout; none in the framework.

| Assertion (expected → got) | Cause | Fix | At `HEAD` |
|---|---|---|---|
| close turn `Ok` → `native projection backing received an effect from a different Source` (cancellation) | The harness closed from a fresh effect Source. | `finish()` closes under the advancing caller. | yes |
| allocation receipts `(0, 0)` → 622 bytes (genuine) | Card content was parsed during the decision. | `CanonicalScan`. | no, card |
| inverse of `set-frame-flags` restores unset flags → `Some(false)`/`Some(true)` (genuine) | The retained setter stored the default flag. | It stores it unset. | yes |
| turn `Ok` → `projected source binding was granted less original work than its quote` (both) | `ChangeDataFields` quoted no work for binding its equality sources. | `DataFieldsDecision::work_demand`. | yes |
| receipts `(0, 0)` → `(8, 0)` (genuine, inverse of `delete-parent-page`) | `ParentCreationOutput` did not record the page cache allocation. | It records the actual extent. | yes |
| close turn within its quote → 7712 copied for 6104 quoted (both) | The batch owners quoted `fixed()` for dropping a finished rows owner. | Shared `rows_release_demand`. | yes |
| receipts `(0, 0)` → `(5632, 0)` (both, `replace-document`) | `LayoutValidationCursor` did not record its index and continuation allocations. | It records them. | yes |

The cancellation test does not loop: every turn loop in it is bounded. It takes minutes because it runs about 30 cases at 7 cut points.

## Failures of `core.log`

"Card" says whether the card work caused the failure.

| # | Test | Card | Cause | Fix |
|---|---|---|---|---|
| 1 | `semio_payload_law_layout_mutation` | no | `delete-page` and `delete-character-style` invert to 2 rows but declared the default 1. `edit-story` and `create-layer` had the same gap without a fixture showing it. | `x-semio-inverse-rows: {fixed: 2}` in the four leaf schemas. |
| 2 | `kinds_match_the_canonical_schema` | yes | The `UpdateCardFrame` branch sat in the middle of `M/🔣️.json`; Rust declares it last (binary tag 60). | Branch moved to the end. |
| 3 | `ordinary_layout_cancellation_...` | no | The harness closed a half-finished edit from a fresh effect Source, while its projection backing belongs to the caller that advanced it. | `finish()` closes under that caller with `close_original_source_effect_step`. Then the later defects in the table above. |
| 4 | `a_drag_edited_in_history_replays_its_downstream` | no | The uncommitted replay result of the first attempt was dropped; the store requires it to be retired. | `store.retire_replay_result(result)`. |
| 5 | `create_page_obeys_the_inverse_and_absorb_laws` | no | The test cloned `page-1` with its frames, so `frame-1` existed twice. | The new page has no frames, like the sibling tests. |
| 6 | `delete_page_obeys_the_inverse_law` | no | The base was invalid: `page-2` was not a member of its spread. | The test adds it to the spread. |
| 7 | `every_committed_inverse_fits_...` | no | Fixture root resolved at the wrong depth. | `../../../../🧪️tests/🧫️fixtures/🧬️mutations`. |
| 8 | `frame_mutations_are_no_ops_when_target_missing` | no | The test expected a frame to be created in a missing layer. Validation refuses that: every frame needs an owning layer. | The test expects the refusal and an empty inverse. |
| 9 | `semantic_kinds_cover_every_variant` | partly | Stale count. 48 minus the removed `set-drawing-text`, plus `create-paragraph-style`, `delete-paragraph-style`, `create-parent-page`, `delete-parent-page`, `create-spread`, `delete-spread`, `set-page-spread`, `reorder-layer`, `set-parent-page-content`, `replace-document`, `set-page-background-drawing` (all before the card work) and `update-card-frame` is 59. | 59. |
| 10 | `graph_validation_witnesses_...` | no | The harness handled only `replace`; the corpus also uses RFC 6902 `add` and `remove`. | The harness applies all three. |
| 11 | `preexisting_neutral_semantic_witnesses_...` | yes | The corpus gained the five card cases (24 to 29). | 174. |
| 12 | `genuine_generic_issuer_...` | both | Card: the retained decisions checked content with `CardContent::parse` and `canonical()`, which allocate outside the receipts (622 bytes). Behind it, older: the retained setter stored `locked: false` / `visible: true` where the cold apply stores the flag unset, so the inverse of `set-frame-flags` did not restore the document. The case count is 241 + 5 card cases. | A resumable, allocation-free `CanonicalScan` in the card content module, used by `validate_card` and, 256 bytes per turn, by both retained decisions. The retained setter now stores the default as unset. 246. Then the later defects in the table above. |

## Follow-up: the three points left open

### 1. Retained card rules

The earlier note that `📋️program.rs` did not check cards was wrong: it already called `validate_card` and checked the link. The real gaps were these.

- It scanned a whole card in one turn. It now scans kind and content 256 bytes per turn.
- Retained `create-parent-page` and `set-parent-page-content` never reach that program and checked no card at all. `CardAdmission` (in `M/🧳️retained/🎚️simple/🦀️.rs`) now applies kind, canonical content and link to both, with one bounded read per turn, and the diagnostic carries the cold message. The TypeScript retained `create-parent-page` does the same. There is no TypeScript retained `set-parent-page-content`.

The shared corpus `🧪️tests/🧫️fixtures/✅️validation` gained card cases with their messages (documents 67 → 90, parents 12 → 18). Cold Rust, retained Rust, cold TypeScript, retained TypeScript and the AJV oracle all read it.

The other content rules these two paths skipped are covered by the second follow-up below. `CardAdmission` no longer exists.

### 2. TypeScript counterparts

| Rust fix | TypeScript |
|---|---|
| Flag stored unset by the retained setter | Not needed: no retained frame setter; the cold apply already stores it unset. |
| Inverse row counts | Shared JSON schema. |
| `ChangeDataFields` work quote, batch rows release quote | Not needed: the twins model no work units and no rows owner. |
| Allocation receipts (parent creation, validation cursor) | Already reported as `capacityBytes`. |
| `CanonicalScan` | Not ported: TypeScript has no allocation receipts and validates a card in one step. |
| Card rules in retained `create-parent-page` | Ported. |

### 3. `set-parent-page-content` inverse rows

It now declares `x-semio-inverse-rows: {bounded: 4096}`, the existing form for document-dependent counts. It returns one row per page using the parent plus one, so more than 4095 such pages are refused as `mutation.too-large`.

Before, it declared 1. By the store's check (`inverse rows + 1 > declared + 1` → `VcsError::TooLarge`), the edit itself was refused, not the undo and not partially, as soon as **one** page used the parent. This is read from the store code; the new law `replacing_content_of_a_shared_parent_page_declares_every_restored_page` proves the row count, not the refusal in a running app.

## Runs of the follow-up

### Ran and passed

| Run | What | Result |
|---|---|---|
| `mutations-21` (provisional: the build could skip an edit made while it was queued) | `layout-mutations` (2 unit, 70 laws, 1 structure) | 73 passed, 0 failed |
| | `layout-model` | 2 passed, 0 failed |
| | `layout-model-validation-tests` | 8 passed, 0 failed |
| bun | canonical schema and mutation suite (`runLayoutCanonicalTests`), `checkRetainedGraphValidation` | both passed |
| bun test | the 8 `bun:test` files under `@/🧬️schema` | 16 passed, 0 failed |

`mutations-20` (filtered) failed 3 tests because the new corpus patches used the `-` array index, which the Rust patch helpers do not read; the patches now use numeric indices.

### Not run

- `layout-diff` and the card crate since the follow-up edits.
- The TypeScript files under `@/🧬️schema` that export check functions without a `bun:test` wrapper and are not reached by the two entry points above, and no TypeScript type check.
- The new Rust laws were not run before their fixes, so none was observed failing first.

## Second follow-up: parent content has one set of rules

Retained `create-parent-page` and `set-parent-page-content` now run the document's own content and thread rules (`📋️program.rs`, `check_parent`) over a graph made of the proposal and the document's stories and links (`✅️validation/🧳️retained/🗄️proposal`). Nothing builds a candidate document. The cursor binds both originals, receipts its index and continuation, and takes bounded turns. The card-only `CardAdmission` is gone. TypeScript does the same through `parentAdmission` in `✅️validation/🧳️retained/🟦️.ts`.

Corpus: `parents` 18 → 33 (one case per content and thread rule; every refused case names its message), new `parentHeaders` (5, create only: a replacement keeps the held header) and `replacements` (2, set only: inheritance collision is unreachable for a new id).

### TypeScript check files

Seventeen check files were reached by no entry point; their oracles lived only in the ticket `26/09/23/LAYOUT-FEATURE-COMPLETE`. `@/🧬️schema/🧪️tests/🧳️retained/🟦️.test.ts` now runs all of them (18 checks, with independent oracles). Two were broken:
- `📖️story/🧪️tests/🗺️plan.ts` read a corpus shape that no longer exists. It now derives its witnesses, refusals and unchanged cases from the current corpus.
- The debug-scalar oracle exempted U+FF9E and U+FF9F, which both the fixture and Rust escape.

### The store law

`parent_content_replacement_commits_and_undoes_through_the_store` commits through the batched publication (`begin_apply_batch`, the editor's document lane) with 1 and 3 inheriting pages, undoes, and compares documents. Plain `store.dispatch` does not enforce the declared rows, so a law on it cannot catch the refusal.

**It was not observed failing on the old declaration.** The red run with the bound withdrawn used plain dispatch and passed, which is how that was found; the bound was back before the batched version first ran, because the app builds from the live tree. That the batched path refuses an under-declared edit is read from the store's fold check.

It did expose a second defect: `OwnedLayoutStore::close` (host) spun for ever after a batched publication, because it funded each turn with exactly the quoted demand for a zero-byte body. It now funds a floor above the quote and panics with the phase witness if it stops progressing.

### Runs

Red before the fix: `mutations-23-red` — `retained_parent_admission_refuses_with_the_cold_message` reported 14 differing verdicts. TypeScript retained likewise failed on the new corpus before `parentAdmission`.

| Run, after the last edit | Result |
|---|---|
| `mutations-25`: `layout-mutations` (2 unit, 72 laws, 1 structure) | 75 passed, 0 failed |
| `layout-model` | 2 passed |
| `layout-model-validation-tests` | 8 passed |
| `layout-diff` | 23 passed |
| card crate | 7 passed |
| bun test: 9 files under `@/🧬️schema`, including the 18 previously unreached checks | 34 passed |
| canonical schema/mutation suite and retained graph validation (bun) | both passed |

Not run: no TypeScript type check; no editor, viewer or IO crate; no run of the app.

## Follow-up: the two frame test packages (`full.log`)

The earlier runs never built `layout-mutations-frames-tests-1` and `-2`.

- **`update_card_frame_sets_content_and_link_and_the_inverse_restores_both`: the test was wrong, not the mutation.** The only differing field was the layer's `object_ids`. The test pushed the card frame into `pages[0].frames` without listing it in `layer-1`, which `validate_document` refuses; applying any diff re-derives the membership. The base now lists it and asserts that it is admissible. New laws cover undo and redo cold and through the retained preparation, with and without a link and with the empty record `{}`.
- **30 diff failures: `"content": null` is the canonical form.** `FramePatch` writes every singly optional field as `null` when unset and omits only the doubly optional ones (`fill`, `stroke`, `thread_next`, `link_id`). The schema already allows `null`, and the TypeScript parser and diff-algebra golden check agree. 16 committed `🔺️diff/🔣️.json` files gained the key after `layer_id` (19 patches).

| Run `mutations-27` | Passed |
|---|---|
| `layout-mutations` (2 unit, 73 laws, 1 structure) | 76 |
| `layout-mutations-frames-tests-1` | 98 |
| `layout-mutations-frames-tests-2` | 98 |
| `layout-diff` | 23 |

0 failed. `mutations-26` did not compile (a wrong crate path in a new test) and ran nothing.
