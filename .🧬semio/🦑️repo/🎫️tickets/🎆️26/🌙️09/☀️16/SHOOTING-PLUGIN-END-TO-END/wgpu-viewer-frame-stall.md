# WGPU Viewer frame stall

The guest accepted the Viewer action while Editor frame 102 was preparing. The same browser console records sibling publication at line 12244, the new `shooting-view-scene` render at line 12245, revision acknowledgement at line 12312, and Shell Viewer role at line 12445. Presentation telemetry shows Editor generation 102 was still published at 262.884655 seconds. The browser hit registry numbered it 23 and retained the Editor’s Scene, Icon, and inspection surfaces.

Generation 103 deferred for dispatch, then generation 104 entered Build at console lines 12696–12704. The last generation 104 transaction observation was `transactionRouteIntents` at 263.639275 seconds, with 328 observations in that phase. The browser Worker continued to 381.277305 seconds, with 7,716,107 `workerTick` observations on its last input batch. The browser fault field stayed null. The evidence locates the stall after guest switch and before preparation of the first Viewer frame.

The component-surface close barrier is the first owner to instrument. Removal of scene-state owners with World3d or IconRender mount kinds requests external close. The frame input pump drains the creating session under its original authority, then drives external Asset, World, and optional Engine retirement. Frame admission and continuation are gated during the close. World/engine refusal is latched in the host close owner and currently lacks a diagnostic. Check the bridge request and admitted owner IDs, frame-job retirement phase and paid progress, external phase/fault, and terminal acknowledgement. If the bridge is not pending, check snapshot publication and browser original output encode admission. The current trace cannot distinguish these gates.

Transient frame close does not signal cancellation. It moves the existing worker authority to close and retires its alias. The alias shares the browser source cancellation node, and an independent explicit frame failure/overrun could signal it. The focused `wgpu-frame-job-unit` fixture checks that the original caller remains uncancelled and admits a new frame after transient closure. The World retirement entry checks cancellation and normal step yield, while its caller checks retirement yield. The browser invokes that path through ordinary value turns, so live cancellation or an actual refusal needs evidence before changing that guard.

## Browser scheduling correction

The host knew that a component surface close needed another turn. The browser tick answered both its page wake and its immediate worker continuation from runnable frame work alone. Once the creating frame retired, the close could be the only pending work. Cancelled decoder completion had no independent page wake.

The WGPU browser worker now requests a page frame while the exact close bridge is pending. The page transport coalesces these requests through its existing animation frame and in-flight batch gate. The immediate worker continuation remains tied to runnable work. The replay covers the busy frame, two close-only turns with the prior snapshot, and closure. The focused WGPU test first reproduced a missing page wake and then passed with the existing runnable-worker test. SQLite independently reproduced all four results. Ajv validated the language-neutral fixture.

Read-only asset audit found that an uploaded SVG pane closes immediately. A replacement still drawing can require bounded close work. A World response whose fetch owner is still checked out keeps its asset ledger in flight. Failed browser handback preserves the exact owner for a later attempt. A sealed decoder session keeps its asset scheduler active until terminal, and cancellation alone does not wake the page. These paths make the paced close wake necessary while leaving the exact retirement gate intact.

## Terminal acknowledgement demand

The next real run reached World → Terminal without a fault. The host can admit a new frame on that turn, but may hit its original clock deadline between publishing the terminal receipt and admitting its successor. The next frame is then needed to consume the receipt. Before the correction, the idle host and browser page wake both used the narrower Pending/Active state and could therefore park while the terminal receipt remained occupied.

The host frame-demand census and paced browser request now use Occupied. Frame admission still uses Pending/Active for its barrier, so the successor can enter while the exact terminal receipt is present. The Interpreter acknowledges that receipt in `SceneSurfaceRetirement::close_local_step`, immediately after checking its token. A one-shot acknowledgement diagnostic belongs immediately after the successful `acknowledge_component_surface_close(token)` call there. This change adds no diagnostic.

The neutral terminal-awaiting-ack case failed with the original page wake and passed with the correction. Both focused Worker scheduling tests passed. SQLite independently reproduced all five scheduling outcomes, and Ajv validated the extended fixture. Live Chromium verification requires the renderer rebuilt from this change.

## Rapid switch during layout admission

At cut `0e30432`, the renderer admitted generation 1002 after the external component close reached Terminal. Its Chrome walk stayed in `CloseDocument` for 6,698,313 transaction turns. The phase is reported as `transactionRouteIntents` while the frame is still building its chrome. The host input and an independent styled session both advanced farther, so this is a retained window close during the quick startup switch.

Layout writes its parameters, including an alias of the original cancellation token, one turn before worker admission. The retained UI close queue can take that surface during the gap. Both surface-close branches omitted the caller's existing cancellation witness, so the parameter retiree could only attempt exclusive ownership of the live root. It received Blocked, surfaced a normal Pending close, and kept the Chrome document queue occupied. Both branches now offer the exact witness accepted by the shared layout retirement helper. That helper compares the token nodes before returning an alias and retains the exclusive retirement path for distinct token authority.

The neutral Bun case failed before the change and passed after it. Schema validation and SQLite independently checked shared-root admission close, shared-root refusal retry, and distinct authority. A focused Rust law exercises the actual UI surface close with a funded caller and checks the caller stays uncancelled. The new Rust law passed a syntax parse and awaits native execution. The adjacent Bun group had four passes and two existing source-gate failures in mounted layout parsing and its obsolete session-admission spelling.

The two adjacent failures were `mounted receiving uses original loans and explicit paid acknowledgement` (two existing Tree-sitter error nodes in the mounted layout source) and `mounted session birth borrows original authority and retains pending admission custody` (the test expects `MountedWorkerJobSession::try_admit_owned`, which the existing implementation no longer calls).

Focused command from the repo root

```sh
repo --language=en tools exec --light bun -- test './🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-mounted-layout-unit/🟦️.ts' -t 'surface close returns unsubmitted layout cancellation'
```
