# File-taking actions on server-hosted documents (host-surfaces)

Live TypeScript, plus `hosted-file-actions-1222.patch` (Rust, two instance-0 refusals and their tests, not applied, not compiled; `git apply --check` passes). Nothing was built or run in a browser.

## What "hosted" is today

A server-hosted document does not run its instance on the hub. It runs the verified browser actor: a sandboxed Worker on the user's own device (`store/👷️worker` → `reserveBrowserActorChild`), loaded from the bundle the hub granted. The hub holds the document, decides every commit and issues the lease (`grant.write`). Actions already reach that actor as `browser-actor-action` requests, and its mutations leave by the document backbone. The refusal came from the shell: it only knew the local plugin handle for file actions.

## Decision

Neither of the two options as written is needed.

- (a) Sending pages to a hub-side instance: there is no such instance. It would need a new hub protocol and hub-side execution, and would move the file off the device.
- (b) Decoding in a second local instance against a snapshot: it would submit mutations computed outside the granted actor, and copy the snapshot for nothing.
- Chosen: cross the same natural-source events and 64 KiB pages into the verified actor that already owns the document, as one more authenticated action payload. This is (b) with the instance that already exists.

Reasons: the event log and permissions stay the hub's (mutations leave the ordinary backbone, the hub authorizes each commit); no new trust in the client (same bundle, same lease, the lane admits only natural-source traffic for instance 0); the file never leaves the device; a short connection loss does not stop a started file (the actor is kept, its mutations wait in the outbox).

## Rust patch

The verified actor's only instance is instance 0, and the natural-source gate refused instance 0 (`natural-source-gate.rs`), so no hosted file could be prepared. The patch drops that one condition and adds a test. A second refusal, found by exchange, sits in `plugin/🏇️mounted-owner`: `MountedOwnerTurnV1::admit` rejected instance 0, which the cleanup and close pumps go through, so a mounted operation in the hosted actor could never retire. The patch keeps the equality check, drops the zero check and adds a test; the live schema of that module (`IdentityV1.instanceId`) now allows 0. **Until it is applied, a file action on a hosted document is refused by the guest at prepare.** The runtime's other checks (live lifetime, publication to the app's live instance) compare ids and do not treat 0 specially, by reading; not run. No overlap with `file-action-job-test-1222.patch` or `ack-fault-1222.patch`.

## Behaviour

| Case | Result |
|---|---|
| No write grant | refused in the worker before the guest is called and before the file is read; "You can only view this document" |
| Document catching up | the file is not started |
| Short link loss midway | the transfer goes on; commits wait in the outbox |
| Actor retired midway | "The connection broke off ... Check the document before importing it again" |
| Cancel | cancel control reaches the guest; nothing committed |
| Guest refusal | "“file” was not imported." plus the notice on the receipt, worded by `settledFaultNoticeV1` |
| Guest success notice | shown, worded the same way |

## Files

E = `renderer/🧑‍🎨engine/🧱️elements`, W = `store/👷️worker/🧷️actor-reservation`, H = `🔨️modules/🌐️browser-bundle/🎯️action-handoff`.

- New: H/`natural-source.ts`; W/`📥️natural-source`; E/`🔌️PluginRuntime/📚️natural-source/🌐️hosted`; W/`🎯️action-dispatch/🧪️tests/natural-source-hosted.test.ts`.
- Changed: H/`🟦️.ts`, H/`📮️requests` (`crossNaturalSource`), the package re-export of action-handoff, the action-handoff JSON schema, W/`🎯️action-dispatch`, E/`🏛️ShellHost` (`🧩️shell-core-state`, `🟢️request-service-operation`, `⚡️host-effects`, `📥️document-load-effects`, `📚️natural-file-action`, `📤️document-transfer-tabs/🔶️scope`), E/`🛠️ShellHelpers/🧾️transfer-checkin-tutorial` (three notices, EN and DE).

## Acknowledgement text

exchange's `ack-fault-1222.patch` adds `notice: option<list<u8>>`, packed `{code, severity, params}`, on the `complete` receipt for success and refusal. The host words it with the shell's fault-notice tables (framework, then `app.faultNotices`), keeps the bytes on a refusal (the password marker is found in them), and ignores its absence. The same applies to Open on a local document. Order: `file-action-job-test`, then `ack-fault`; this TypeScript works before and after.

## Tests

| Suite | Result |
|---|---|
| `natural-source-hosted.test.ts` (bun): real dispatcher, poll lane, mailbox, schema and driver with a fake guest and hub: success, success notice, refusal, cancel, short loss, catching up, actor lost, no write permission, foreign events | 9 pass |
| `original-media-dispatch`, `mounted-download` (bun) | 3 and 3 pass |
| `natural-source` driver, runtime, file-actions (bun) | 15, 6, 7 pass |
| vitest: document-load-effects, package-routing, open-secret, picked-file-opening | pass (143) |
| vitest: `💾️media-export-and-natural-files` | does not load: `🕸️NodeGraph` imports `./♿️outline`, which is missing (another owner) |
| `tsc` over the touched modules | no new errors in the new files; a narrow run cannot check `action-dispatch` (its hub type is assembled by other modules) |

## Unverified

- Nothing crossed a real actor Worker: structured clone of 1 MiB per request, the raw WIT shape of the `natural-source-prepare` event with `action`, and the patched guest accepting instance 0.
- Whether the guest's mutations of a file action reach the backbone through `driveTurnResult` (the fake commits there).
- Each step is one actor action (30 s timeout each); a guest that decodes for long is polled by one action per turn.
- A guest fault mid-transfer retires the actor and starts recovery, as for any unconfirmed action.
