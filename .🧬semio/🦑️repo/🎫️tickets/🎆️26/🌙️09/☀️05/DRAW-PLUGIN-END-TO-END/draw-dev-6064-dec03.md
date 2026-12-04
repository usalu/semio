# Draw Development Server, December 3

The user asked to run Draw dev if it works. Port 6064 initially refused connections. The registered `repo ./📜️script.ts dev playground draw react prototype` route acquired 1,200 MiB and completed synchronization. Its `playground:components` owner reported 28 stale descriptor inputs and began a duplicate native emitter rebuild before it served any traffic. I cancelled that owned request through its capacity parent. Session 87298 exited 130.

The repository's published-component prepare, activate and serve stages then started under one managed 1,200 MiB request, session 90078, using the documented stale-component serve mode. Prepare and activate exited zero. The server and served Draw receipt both returned HTTP 200 on port 6064. The page reported HMR enabled. The served Wasm is `774d8130d4536775903514a8c62d736bacd2695a3a7e5cf0ef753e6696bdd225`, the previously browser-tested publication. The dev server was left live.

The retained-cut Wasm publisher 66568 remains independent. It reported 498 compiled units after 21.4 minutes of builder time, with no staged component yet. A successful response from today's dev session confirms server startup and served identity. Strict live-source activation and the current full browser bracket remain open.

## Acceptance while dev is running

The existing strict Draw bracket owns its server and hard-codes port 6064. It cannot bind that port while this user-facing dev instance owns it. The serve owner supports an alternate admitted port and independently seeded module, activation and extension roots for a different agent session. A same-agent request for the same variant and profile can return the existing serve lease, so an alternate port alone does not isolate a strict bracket. The exact served receipt must be verified after any new publication. The dev server was left live while the retained Wasm build reached 728 compiled units.

## Restored after memory pressure

The host warden cancelled the dev orchestration process under critical compressed-memory pressure at `1796331120113`. Session 90078 exited 137 and port 6064 briefly refused connections. The same alarm burst cancelled the retained publisher's Cargo process. Its recorded run `wmd9Maz` ended with zero components linked, 776 reported compiler units across the run, and one failure. Outer session 66568 exited 1. No newer publication was produced.

The previously successful prepare and activation still qualified. I restarted only the managed serve stage rather than repeating prepare or running a compiler alongside it, using live session 57529. The host granted 1,200 MiB after pressure relaxed. Port 6064 returned HTTP 200 again. I opened the local URL in the in-app browser, waited for plugin initialization and verified the Drawing editor with its Canvas tab and action controls. The working tab and server were left open.

## Verified after the latest reachability report

The host warden also stopped the HMR-enabled replacement. The managed serve restarted with HMR off under the same 1,200 MiB reservation. Session 96711 is serving the previously verified publication on port 6064. On December 4 local time, the loopback GET returned HTTP 200, and a fresh Codex browser tab loaded the Drawing canvas, Editor and Viewer controls, and Actions menu. I left that tab and server open. Reload the page after source changes while HMR is off.

## Separate port for strict browser acceptance

The ticket harness now takes `S_OS_PORT`, defaults to 6064, uses the selected loopback origin for its receipt, core and browser probes, and records the origin in its report. It checks the port announced by the managed server. The preflight verified that port 65536 is rejected before any stage and that port 16065 is recorded correctly while the unchanged strict gate rejects the older publication as stale before preparation. An independent run must also open a unique agent session. The dev owner keys active leases by agent, variant and profile independently of port. Binding a fresh publication in a second session remains to be verified.

I verified the session lifecycle separately with a unique, temporary `draw-strict-probe-*` agent. The calling Bun process owned the session until it ran `repo session close <probe-id> --force --json`. A child given `environment.SEMIO_AGENT_SESSION` from the `repo session open --json` response attached to exactly the probe session, and the scoped close returned the same ID. The existing Draw dev server still returned HTTP 200 after cleanup. For the strict bracket, the orchestrator must stay alive across `repo capacity run`, then close that same independently verified session ID after the bracket's managed server exits. The live server on the alternate port still needs a fresh publication to test.

## Refreshing the existing 6064 instance after publication

The live serve owner holds the artifact lease for the current content-addressed package. The serve entry seeds module and activation directories scoped to the agent before launching Vite. Its existing-lease branch exits before seeding, so reissuing the same `serve` while the old owner is alive cannot refresh that instance. The Vite receipt watcher observes its scoped receipt. The on-demand runtime can stage components through its own protected materialization path, but no ordinary shared `prepare` or `activate` route was found that reseeds an already-running Draw serve instance. Plan a controlled replacement of only the verified 6064 owner after the independent strict browser bracket passes, then prove the new served receipt and core digests at 6064. No live instance directories were changed during this inspection. The owner paths are `♻️activation/🌐️serve/🟦️.ts` lines 101–118, `♻️activation/🪪️instance/🟦️.ts` lines 119–130 and 180–200, and `🔌️vite-plugins/🚀️activation-vite-plugin/🏭️runtime/🟦️.ts` lines 91–121 and 211–215 under the dev module.

## Strict bracket resolves the authoritative model directly

The bracket now follows the canonical Draw head instead of requiring a unique hash pair anywhere in retained history. The owner can retain different generations with identical Wasm and semantic hashes when their source, emitter or image bindings differ. Before any preparation, the bracket verifies the active model's binary hash and compares its semantic descriptor with the published browser receipt. The later checkpoints still verify the complete model and browser receipts and three served core hashes. An isolated probe reproduced the redundant history scan before the change. After it, the same pinned model reached the mocked support boundary without scanning history and without launching a build or server. A separate strict probe again refused the stale live source before any stage.

## Restored after the subsequent memory cancellation

The host watchdog cancelled Vite PID 49850 at `1796354501699` during critical compressed-memory pressure. The journal recorded 2,317 MiB available and 745.49 MiB/s swap. The managed owner reported SIGKILL and session 96711 exited 1. Port 6064 refused connections. I started only the managed serve stage under session 95516, retained the same 1,200 MiB nominal reservation and kept HMR off. During the restart I stopped the owned post-failure TypeScript replanning process after confirming the old Nx failure and process identity. Port 6064 returned HTTP 200 from new Vite PID 11325. Its served Draw receipt also returned HTTP 200 with the expected Wasm and semantic descriptor pin. The new server remains live.

## Port 6064 recheck

2026-12-04T05:12:28.274Z — The managed Draw dev session remained active. A host loopback GET returned HTTP 200. A new Codex browser tab opened the same URL and mounted the Draw editor, the Drawing canvas, Editor and Viewer controls, and Actions. Demo initialization was in progress during the browser snapshot. The in-app tab was left open. No server restart was needed.
