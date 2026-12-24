# Inspector hardening

## Baseline
- `test -p editor-commands-tests -p editor-panels` before the fixes did not reach Layout: `semio-os-io` failed with 9 errors (`🧰️framework/.../🚪️io/🧭️io-mechanism/🦀️.rs:1035` unresolved `semio_os_store_envelope`; `E0223 ambiguous associated type` at 992/995). The new tests were therefore never seen red.

## Applied (not yet compiled)
- 1-3 patch-frame: kind, story, thread and wrap-mode checks with localised faults.
- 4 numeric input faults in patch-frame, patch-page, patch-document.
- 5 unknown parent page fault.
- 6 delete one / all unused links (patch-document, inspector links section).
- 7 image relink (delete + create at the same index; parent frames via `parent.linkId`).
- 8 guide reorder. Names already editable for spreads, parent pages, paragraph and character styles. No name field: stories, links, guides. No reorder mutation: spreads, parent pages, stories, paragraph styles, character styles, links.
- 9 faults moved to `LayoutFaultNotice`. The export package fault already had an en/de notice in `🕹️layout-play-app`.
- snapToBaseline already rendered as a toggle (`field_row`); test added.

## Closed out (no build run after the edits)
Done in source: items 1-9 and the snapToBaseline test. Nothing is compiled or tested; the post-fix build was cancelled.

Open: compile and run; `semio-os-io` must build first (see Baseline).

Tests that matter:
- `editor-commands-tests`: `refused_patches_raise_coded_faults_that_both_languages_name`, `accepted_patches_emit_exactly_the_named_mutations`, `a_relinked_image_frame_keeps_its_place_and_unused_links_are_gone`, `typed_editing_vectors_reach_native_layout_state` (fixtures: `patch-document/🧪️tests/🧫️fixtures/🔣️refusals.json`)
- `editor-commands`: patch-frame `inherited_commands_apply_actual_shared_mutations`, `open_tests`
- `editor-panels`: `links_guides_and_image_frames_expose_their_management_controls`, `snap_to_baseline_is_a_toggle`, the node-limit laws (new links section)
