# Grid3D same-actor terminal integration: production seam and real red test

## Actual runnable test owner

`✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎞️mounted-run/🦀️.rs` mounts the real `VcsArtifactApp<EditorApp<Grid3dEditor>>`. It is attached as `mounted_run_laws` by editor `🦀️.rs:1449–1450`. `Mounted::open`, `start`, `retained`, and `close` use the real app, host caller, job, transient store and retirement. `host_turn` currently hands every outbox `DispatchAction` back through `dispatch_fixture_action` (lines 59–70), thereby letting the old external `commit-fill` route make a completion test pass.

The first red test should be added to that attached test module (not a mock or model). Introduce a private `host_turn_without_fill_dispatch` by extracting the body of the existing `host_turn` into `host_turn_policy(app, meta, cx, forward_fill: bool)`; have the old `host_turn` call it with `true` and the new helper with `false`. Within the existing `for effect in effects` loop, before calling `dispatch_fixture_action`, consume `Effect::DispatchAction` whose action equals `"commit-fill"` when `forward_fill` is false. Forward all other actions as before, and keep maintenance, publication, result acknowledgements, fault reporting, dirty scopes, and paid close identical. Do not feed the suppressed action back as a synthetic typed result or call the editor reducer directly. Then add this exact test body in the same module:

```rust
#[semio_framework_async_macros::async_test]
async fn completed_fill_settles_without_a_host_commit_action() {
    let document = stretched();
    let mut mounted = Mounted::open(&document).await;
    assert!(mounted.retained().await.is_none());
    mounted.start().await;
    let mut settled = None;
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        let said = host_turn_without_fill_dispatch(
            &mut mounted.app, &mounted.meta, mounted.scope.cx()
        ).await;
        assert!(!said.iter().any(|line| line.starts_with("fault: ")), "{said:?}");
        if let Some(cells) = mounted.retained().await {
            settled = Some(cells);
            break;
        }
    }
    let cells = settled.expect("actual completion must publish on its originating actor");
    assert_eq!(cells.len(), (document.width * document.height * document.depth) as usize);
    assert_eq!(mounted.document(), document);
    mounted.close();
}
```

Expected current behavior: the original job queues `commit-fill`; the test drops that external dispatch, so the real transient has no completed payload and the `expect` goes red. Confirm the full-domain premise and actual failure under the real test target before relying on it; unrelated earlier fixture/compiler failure is not red evidence. This draft has not been installed, compiled or run. After the change, this same test must pass with no external commit dispatch; retaining the old dispatch alongside a new actor publication is not itself proof of one-shot behavior. Also instrument actual `accepted_receipt` and assert exactly one accepted transient publication and full-domain payload before paid retirement.

## Minimal connected production graph

1. `🔌️plugin/🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs:26–54` currently creates an identity-bound request before `ToolRunJobSlot::new` mints an operation. Allocate one actual `OperationId` at job admission and pass the same ID into slot and app-typed recipient; update both request reconstruction adapters. Bind the recipient to the real instance, exact `ToolRunIdentity`, document incarnation/revision and declared transient lane. The canonical `HostEffectOwner::ToolRun` is provenance only and must not be used as a permit.
2. In Grid3D `…/editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs`, replace the success `finish_success`/`dispatch` completed-fragment path with a producer-owned typed `Grid3dTransientMutation::SetSolve` source that accumulates the *whole* domain under actual retained work grants. Hook `fault()` and the existing settled preview acknowledgement so only producer-certified useful partial faults can yield a full-domain candidate. `stop`/cancellation, generic or empty fault yield no candidate. Prove the existing Grid3D transient factory can admit the actual final item without an unbudgeted clone.
3. In `🔌️plugin/⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs:98–150,179–198`, use the actual `job.origin.outcome()` and its acknowledged descriptor to couple candidate and terminal result before fault/cancel converge. Continue to apply the existing `ToolRunMachine::apply` through `ToolRunLedger::apply_event`: it already rejects mismatched run/generation and illegal states. The reducer does not authorize publication on its own.
4. A real same-instance ToolRun settlement owner must retain the original candidate, operation, exact actor/binding, pending publication and receipt across suspension, refusal and run-entry removal. `ToolRunEntryRetirement::capture` currently discards identity (`identity:_`); its paid close must retain and exhaust this owner. An accepted Abort, newer run, changed base/generation, actor close or cancellation revokes the exact settlement before atomic application, including between admission and the final store swap. A late cancellation must not roll back an already accepted receipt.
5. Use existing `InstanceStores::begin_transient_publication` for the *typed original mutation* and extract/share the actual transient driver from `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`: real supersession/withdrawal, funded `advance_publish_one`, `record_published`, `accepted_receipt`, exact acknowledgement and bounded retirement. Preserve the old visible transient until an accepted atomic application; on admission refusal keep the same owned mutation. No fabricated mounted-operation context or client arguments authorize this route.

## Neutral cases applied to the real integration

Use the existing language-neutral `wfc-actor-settlement-cases.json` and `wfc-run-effect-lifecycle-cases.json` as expected laws, but drive real Grid3D jobs and real store receipts. In addition to the positive test above, add these real cases at controlled suspension points provided by the actual owner, not payload fields:

- **Stale:** start A, hold its real candidate immediately before atomic application, start B or change generation/base, resume A. Assert no A accepted receipt, unchanged previous completed transient, and exact A owner retired; B can subsequently complete. Include equal-low-32-bit run IDs where the real issuer supports them.
- **Cross actor:** use two independently `Mounted::open` instances, retain A's actual owner, offer it only through the real actor-bound admission seam to B. B refuses and its previous payload stays unchanged; A retains the original item and can settle once. A duplicated numeric run or payload identity grants nothing.
- **Cancel:** stop a real job after a preview and at the pre-commit suspension; drain until retirement. The previous transient and document remain unchanged, no accepted receipt appears and no later turn publishes. Contrast a genuinely useful settled fault with a generic/empty fault using the real producer outcome, not a crafted enum.
- **One shot and backpressure:** force the real preparation factory to refuse once, verify the original item and visible root remain, restore it, accept exactly one receipt, then drain/replay without a second acceptance. Test exact duplicates, conflicting duplicates, gaps, full-domain ordering, and ordinary small fills.

The neutral Ajv and SQLite fixtures previously passed as model/oracle checks only; none is a real mounted integration pass. Source inspection `20261229T205312969Z-96484-rx5w87`, `20261229T205335828Z-1074-gyehou`, `20261229T205341018Z-2204-o5oiio`, `20261229T205356427Z-4973-9kw111`, `20261229T205406132Z-6888-3o7la9`. No runtime input, held cut or compiler was changed.
