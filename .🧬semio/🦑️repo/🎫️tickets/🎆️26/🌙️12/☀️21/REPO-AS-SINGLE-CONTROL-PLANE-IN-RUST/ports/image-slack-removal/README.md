# image-slack-removal

`sh apply.sh` checks, `sh apply.sh --apply` writes. Thirteen files removed, twenty-four changed or added. Nothing applied by me. Cut on the live tree with `disk-recovery-reds` in it.

## Removed, one line each

Paths below `📚️library/🏗️build/`.

| File | Why |
| --- | --- |
| `🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts` | No caller: the writer row is gone (the directory test asserts it), its policy fields are gone from the schema. |
| `…/🖼️image-slack/🧪️tests/🟦️.ts` | Tests the removed module (14 reds). |
| `…/🧪️tests/oracle.py` | Oracle of the removed `decideImageSlackV1`. |
| `…/🧪️tests/🧽️slack-due/🟦️.ts` | Tests the removed `slackFloorV1`; the due rule of compaction has its own oracle. |
| `…/🧪️tests/♻️reclaim/🟦️.ts` | Tests the removed module and its two adapters; the real native reclaim it also ran is covered by the native-build reclaim tests. |
| `…/🧪️tests/♻️reclaim/🔣️receipts.json` | Fixture of that test. |
| `…/🧪️tests/♻️reclaim/🔣️diagnostic.json` | Fixture of that test. |
| `…/🧪️tests/♻️reclaim/🔣️online-rust.json` | Fixture of that test. |
| `🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` | Imports `staleDaemonDecisionV1`, which does not exist. |
| `🧺️fleet-collect/🧪️tests/stale-daemon.json` | Its fixture; all its facts are rows of `🧫️fixtures/stale-daemon.json`. |
| `📚️library/⚡️caching/…/📥️opening/♻️reset/🧭️volume/🟦️.ts` | No command, schema reference or Rust file reaches it; its only production reader was the removed reclaim function. |
| `…/♻️reset/🧭️volume/🧪️tests/🟦️.ts` | Tests the removed module. |
| `…/♻️reset/🧭️volume/🧪️tests/🔣️.json` | Fixture of that test. |

With the volume check also go: its test in `♻️reset/🧪️tests`, three definitions of the reset schema (`ImageRecoveryEnvironment`, `ImageRecoveryVolume`, `ImageReclaimSkipReason`), the `ImageSlack` numbers of disk-recovery (read by nothing else), and its seven rows in the bazel scopes list (edited by hand, not regenerated). Searched: the framework, `.cargo`, `.github`, `.devcontainer` for every export, the env variable name, the schema definition names and the path.

Stale daemon: the one case without a twin is "look again before ending, else `daemon-observation-changed`". The product pins pid and creation time in `terminate` instead; the new test asserts that pin.

## Behaviour of image-slack against its successors

| image-slack | Successor | |
| --- | --- | --- |
| measure allocated against used bytes of each fixed image | idle compaction `due` | there |
| floor: 1 GiB or 10 % | `IMAGE_COMPACTION_RULE_V1` (floor and ratio, tighter on a full host) | there, other numbers |
| in-place reclaim under the exclusive lease, without recreating | `compactOnIdleV1` | there |
| **return freed blocks of a mounted image while builds hold it** | none: the kick had no caller left | **moved**, see below |
| retire a whole elastic image when reclaim cannot help | the mesh gate retires build images below its trigger; `repo cache gc` retires partitions | there |
| never touch the serving store or products | the mesh keeps products and lease images; compaction retires nothing | there |
| stop when the asked free bytes are back | compaction is bounded by time and interval, not by a target | not moved: it destroys nothing, so there is nothing to stop early for |
| detached image under pressure | a detached image is due when written since its last compaction | there |
| skip reasons and result lines in English and German | one line per image in both languages; the refusal of the kick keeps its bilingual cause | there, shorter |
| refusal names the slack per image and the command | `repositoryImageHoldersV1` names the host bytes per image | partly; slack and a per-image command not moved |
| receipts (`readImageReclaimReceiptV1`, `ImageReclaimOutcomeV1`) | `IdleCompactionOutcomeV1` | read only by the removed tests |

### The moved behaviour

`compactOnIdleV1` now asks `returnOnline` when the exclusive try ends `lease-timeout` or `compiler-active`. New result `returned` (`zurückgegeben`). It does not stamp the image, so the full compaction is still due later. The real port calls the new `returnRepositoryImageBlocksOnlineV1` (the existing kick: shared lease, nothing detached, moved or recreated; shards included). **This changes what `repo cache gc --reclaim` does to a held image: it now trims it.** Tests: `🔣️return-online.json` against SQLite, the images test, and one case for an unmounted image.

## Two deviations from the order, please check

1. `ImageReclaimOutcomeV1` is not moved. It is the reading of a receipt that only `reclaimImageIfQuiescentV1` produced.
2. I removed `reclaimImageIfQuiescentV1`, its receipt type and the receipt definition in the reset schema. It was the module's reclaim port, had no other caller, and was broken live: it read `imageSlack.reclaimProfiles` and `servingProfiles`, which the schema no longer has (both were type errors, and the call ended `inspection-failed`). Its exclusive half is what `compactOnIdleV1` does; its online half is the moved kick.

## Other mentions

Cleaned: literal-deadlines ceilings, image-lease-readers allowlist, statfs fixture, the `image.*` texts of disk-recovery. Kept, because they mean something else: `imageSlackBytes` of native-build, the directory test's assertion that no `image-slack` writer exists.

## Result (copy of the checkout, sandbox)

Passing: idle 3 and 4, reset 3+3+2+1+2, directory 2, stale-daemon 6. Type check of the six changed TypeScript files: no new error, two fewer. `disk-recovery/🧪️tests` 33 of 34: the snapshot case needs `mount`. Three laws are red before and after with the same kind of findings, not from this patch: literal-deadlines (2), statfs routing (1), image-lease-readers (4; this patch only takes findings away). Not run: a real image, `repo cache gc`, any Rust.

## After aadd8's review (second cut)

The older kick code became reachable again, so it is repaired here (`👟️kick/🟦️.ts`, `🧰️maintenance`).

1. **Full image.** The canary needs `canaryBytes x canaryHostFreeMultiplier` (2 GiB) free on the host and in the mounted volume; unknown refuses. Images with less room are still kicked, without canary (judged by the fall of the allocation).
2. **Unknown refuses.** A volume list without a `containers` array, an empty one, or a container without volumes, is refused before any write. If the add worked and the read after it fails, the error names `semio-trim`; the existing sweep at the next attach deletes it.
3. **Repeats and overlap.** Each image has `image-kick-<digest>.json` beside `image-compaction.json` (replaced atomically; unreadable means wait one full back-off; if it cannot be written, no kick, except on a full disk). The claim is recorded before the kick, so `returned`, busy and a killed kick count; a second process is refused inside the 60 s interval (new cause `kick-recent`) or the back-off. An exclusive `<image lease>-kick` lease, taken without waiting, allows one kick per image.

The kick corpus was already red (the product had gained the unmap check and the give-back plan): `SolidState`, the `unmap` and `plan` rows and their Python oracle are added.

Tests: `🧱️room` 6/0 (rows against Python), `🔁️kick-repeat` 3/0 (rows against Python, a real second process, two claims at once), kick 12 of 13. The thirteenth attaches a real image and needs `diskutil`: **not run**; I enlarged its image to 4 GiB so that the canary still has room. No new type error. Red before and after alike: shard tests (2), image-lease-readers (1), statfs unknown (1).
