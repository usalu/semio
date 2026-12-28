# Multiple image choices and resource budget

The neutral fixture ✍️answering/🧪️tests/🧫️fixtures/🖼️multiple-resources.json describes three multi-select image choices sharing a 465,093-byte percent-encoded SVG data URI. The SVG payload is valid XML, the source is below the 4 MiB resource limit, and each inline carrier costs 29 nodes, below the 31-node per-image limit. Distinct choice values preserve each image/toggle identity.

With current UI capacities, a resource page costs 9 carrier nodes. All three tiles cost the existing all-options estimate of 7 + 4 × 3 + 3 × 9 = 46 nodes, within the 82-node choice budget. Without resources, the same estimate is 106; the existing multi-choice bound admits two at 14 + 2 × (3 + 29) = 78.

Current choice_page_size(question) always uses image_carrier_cost for the whole source and returns two in both modes. The resource-enabled Try and Viewer renderers thus introduce a second choice page unnecessarily despite all three resource carriers fitting the budget. The choice builder maps each value, label and image together; inspection did not establish a mapping error. Pagination must preserve those bindings and single-choice off-page selection.

Follow-up implementation: thread actual resource availability into both choice page sizing and enclosing question pagination so they use the same per-source carrier price as picture. Preserve inline pricing for non-resource clients and use the bounded placeholder price when a source cannot be rendered, while accounting for pager controls and off-page single selection. Add mounted Try and Viewer regressions that exercise both pages, filters, selected values, independent image resource keys, and node limits; retain a no-resource comparison. Do not treat this fixture alone as a passing behavioral test.

Verification: lightweight Bun URL parsing and decoded payload boundary checks confirmed the data URI prefix and closing SVG tag; arithmetic used the current 512-byte text, 32-item list, and 128 KiB resource-page constants. No native suite was started and no Rust production source changed during this audit.

## Implementation and verification

The shared renderer now prices each source using the same resource/placeholder classification as picture, within the original mode-independent question allocation. The latter remains conservative to keep Try command, validation and Review routing stable even though the command context has no resource availability. Viewer walkthrough chunks use the same resource mode as Viewer controls. The conservative question allocation can still split surrounding questions into more parts than strictly necessary.

The answering regression resource_choice_pages_match_the_carrier_budget exercises the fixture with and without resources, the resulting option pages, and a single-choice off-page selection with previous/next controls and node bounds. Viewer regression resource_choice_chunks_follow_rendered_page_sizes checks resource and inline offsets. These Rust tests are awaiting the already-running authoritative Forms suite; no behavioral pass is claimed yet.

Independent fixture validation: pinned Chromium decoded the exact SVG payload and variants of 465093, 465096 and 465099 bytes as 300 by 150 images in repo run 20261227T003748263Z-81367-nvi55y. This validates the fixture, independently of Forms behavior.

The regression also covers empty, unpageable long URL and over-limit data sources, retaining all choice toggles while showing the fallback notice for sources that exceed the carrier allowance. WindowResourceRequests chooses a page from immutable source/owner/request data; this change adds no allocation or rollback state. A format-only check was canceled while waiting for machine capacity (run 20261227T004049429Z-95214-7evfyo); the existing Forms suite remains the behavioral validation.

## Scoped native verification after the workspace failure

Forms workspace run 20261226T193555199Z-80065-neqgzk ended with exit 101 before either new regression ran: semio-os-store-space-member failed with E0599 for missing take_archived_parent_id on VerifiedMemberHistoryDictionary. Neither regression name occurs in the run output.

The smallest canonical follow-up is one repo test-rust invocation with these exact library selectors:

- semio-s-artifact-forms-forms-diff::mirror::answering::tests::resource_choice_pages_match_the_carrier_budget
- semio-s-artifact-forms-forms-viewer::viewer::forms::component::walkthrough::tests::resource_choice_chunks_follow_rendered_page_sizes

The answering module is defined under the diff crate mirror; Viewer defines walkthrough under viewer::forms::component. The selectors name different packages in the same Forms workspace. The runner uses exact filters, checks that each named test actually ran, and can merge compatible concurrent selections. Both owner crates depend on semio-os-kernel, which depends on semio-os-store-composition and its failing semio-os-store-space-member: a scoped selection cannot bypass that dependency failure. Cargo can reuse unchanged artifacts from the workspace run only when the retry uses the same workspace target directory, compiler, profile, features and environment; confirm that using the new run receipt rather than assuming it. Failed or changed dependencies still need recompilation. No retry or native build was started by this audit. A test-file dry-run was canceled after waiting for capacity without producing a plan.
