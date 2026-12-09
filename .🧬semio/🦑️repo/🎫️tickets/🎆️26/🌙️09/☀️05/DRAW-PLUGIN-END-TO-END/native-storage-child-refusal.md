# Native storage child refusal

Failing condition: the sibling check `nativeStorageSiblingHashV1(nativeStorageSiblingParentDirectoryV1(parent.root),directory)!==undefined` in `readNativeStorageMountedChildV1`. The other four conditions hold. Diagnostic: `diag-child.ts` over `.cache/b/n/m/storage-events.jsonl` shows all 109 child allocations are compiler-state, bytes above maximumPhysicalBytes, and not siblings.

Root cause: the peer's sibling protocol (`📍️sibling`) puts a funded child at `<parent directory>-<hash>` and says the parent root holds no child directory. Journals written by older code hold children at `<parent root>/<hash>/native`. Two such images are still attached: `.cache/b/n/m/1a4bbf52.../native/m` and `.cache/b/n/m/1a4bbf52...d2f5.../native/m`. The mount scan in `🧹️cleanup/🎛️command` found an allocation for the directory, failed the sibling check, and threw the request refusal. That key is not classified as an unfunded or foreign mount, so the run aborted.

Fix: in `💾️storage/🟦️.ts`, `readNativeStorageMountedChildV1` now counts only sibling-placed rows as funded children. A legacy-layout row gives "no funded child", which the existing `unfundedChildDecisionV1` path handles. It tolerates a live holder or refuses with the foreign-mount message that names the mount. The redundant sibling term is removed from the request check. No schema, JSON or fixture change was needed.

Tests: bun test on `📍️sibling` (7 pass) and `🧹️cleanup/🎛️command` (8 pass). No existing test covers `readNativeStorageMountedChildV1`, and I added none.

Open item: if the two legacy mounts have no live holder, the next run refuses with the foreign-mount message, so they need `hdiutil detach`. The 109 legacy journal rows keep their reserved capacity. Nothing in the current design retires them.

## Follow-up: Invalid native storage Event

Method: `diag-events.ts` replays every line of `.cache/b/n/m/storage-events.jsonl` through `nativeStorageEventV1`, the repo's own validator.

Finding: 537 lines, exactly 109 fail. All are `namespace-created` events, which no `Event` oneOf branch accepts. The peer removed that branch on purpose. The test "refuses namespace receipt and event DATA" in `💾️cache/🧹️retirement/🧪️tests` pins the refusal, and no producer emits the event any more. All other lines validate. Replay ends with 5 committed legacy `compiler-state` children, which are charged (about 1.07 GB of 1.61 GB) and sit at non-sibling directories, plus 1 artifact-publication row.

Root cause: the persisted nx cache store `.cache/b/n` is a journal written under the retired nested-namespace layout. The producer, schema and tests agree with each other. The code is not wrong.

Design check: `🧹️whole` retires only a parent with exactly one committed allocation and no child or namespace custody. This parent has child rows, so no code path retires it. A reader that tolerates `namespace-created` would be the legacy compat layer that CLAUDE.md forbids, and the 5 legacy rows could still never be retired.

No source change. The correct fix is to rebuild the disposable store `.cache/b/n`: detach and remove `fixed.dmg`, `image.json` and `m`, plus `storage-events.jsonl` if it sits in the parent. The next run recreates it with the sibling layout. I did not do this because it destroys the cache store.
