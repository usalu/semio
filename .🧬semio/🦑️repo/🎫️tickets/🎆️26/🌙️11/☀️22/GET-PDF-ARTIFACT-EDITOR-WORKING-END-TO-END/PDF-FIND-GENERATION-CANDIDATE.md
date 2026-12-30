# Find generation candidate and mounted routing

## Scope and result

The ticket-only `pdf-find-generation-candidate.test.ts` passed four tests and 26 assertions through `repo tools exec --light bun -- test`. Its candidate uses a checked u64 epoch encoded as canonical decimal text. Explicit Set Query (including the same text) and Toggle Match Case advance the epoch. A continuation preserves it and checks it before incrementing the simulated scan counter. Missing, malformed, noncanonical and out-of-range values are refused, and epoch exhaustion fails closed. A→B→A, a case toggle and a repeated identical edit all reject the earlier effect. The test passes the candidate arguments through the real TypeScript `hostEffectInvocationV1` and JSON wire, then through a proposed guest serializer; its acceptance cases agree with SQLite. The serializer and state machine in this file are an executable candidate, not the actual Rust implementation or a browser integration test.

## Actual PDF target

The editor and reader both register `view_controls_window_definition` from `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️view-controls/🦀️.rs`; its kind is `pdf.view`. The two default page layouts place that kind without an explicit instance ID in `✏️editor/🖼️page/🪟️windows/🦀️.rs`.

The primary browser session builds a base window for every declared kind with ID equal to kind in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts::sessionWindowInstances`. Extra instances have their own IDs. Spawned workspace seeding projects its actual guest layout in `🏛️ShellHost/🪟️spawned-program/🗂️workspace/🟦️.ts`; `🏛️ShellHost/🪟️spawned-program/🟦️.ts::projectSpawnedGuestLayoutV1` takes the leaf instance ID or kind. Thus bare default PDF layouts have a real guest `pdf.view` instance, but this does not address an extra controls window.

A user action is sent to the plugin with a selected window ID and `dispatchViewState` by `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`, and immediate effects receive that same projected view. Retained work finishes asynchronously. In `🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`, primary completion effects use the subscribed session, and spawned completion effects use a freshly built live target; attribution preserves the operation cause but the original projected window view is not visibly carried into this completion handler. The resulting `makeEffectDispatchOne` resolves a view from that target and the guest still requires an exact bound active window. This must be proved in a mounted test before changing action registration under the assumption that a deferred window action will progress.

Paths starting `🏛️ShellHost` above are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`.

## Registration and state work

Relative to the PDF base editor folder, a dedicated `continue-find` would need all of these edits together:

* Add the view-only action ID and bilingual declaration, with required generation text, to `🖼️page/🔭️view/🎬️actions/🦀️.rs`. Keep Set Query separate and treat continuation as a dedicated intent or handle it before intent reduction.
* Add a strict serializer branch before the generic view branch in `🖼️page/🎬️actions/🦀️.rs::edit_from_action`, requiring and preserving generation. Reader `PdfReaderCommand::from_action` calls that same serializer. Add genuine Rust round-trip tests, including malformed and absent values.
* Register the verb alongside Set Query in command roster and transient tool declarations in `🦀️.rs`, `🧰️kit/🧾️pdf14/🦀️.rs` and `🧰️kit/🧾️pdf17/🦀️.rs`, and in `🫧️transient/🔭️reader/🦀️.rs::READER_TOOL_IDS`.
* Add generation to `🖼️page/🔭️view/🦀️.rs::ViewState`, `🫧️transient/🦀️.rs::PdfViewTransient` and its diff algebra, plus `🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs` including retained patch and inverse work accounting. Map it in `🫧️transient/🧵️work/🦀️.rs::view_state` and `set_view`.
* Both retained editor and reader must compare a valid generation before creating or advancing any index; normal user starts publish the next epoch with the first scan, continuations retain it. Layer and document revision changes need cancellation or inclusion in the scan identity. Ensure a cancelled, failed or concurrent publication cannot emit a continuation for an unpublished epoch.

A source-only generation feature could preserve the current literal `pdf.view` routing and improve stale-query rejection when the default window is correctly admitted. It cannot safely claim full correctness or independent-window support: the actual Rust wire, asynchronous completion view, document replacement lifetime and extra-window routing remain unproved. In particular, completion owner capture occurs at completion rather than necessarily capturing the original document mount at job creation; a reset counter may collide after an in-place replacement unless earlier jobs are retired or a nonreused owner identity is included. Mounting before those checks risks an action that stops progress or accepts an old effect. No product behavior change is mounted by this candidate.
