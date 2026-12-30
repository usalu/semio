# Held keyboard activation

A held, unmodified Enter captured on a focused enabled native button now dispatches its replayed keydown before invoking button activation. Cancellation, a synchronous handler-produced click, disconnection, native disabled state (including fieldsets), or aria-disabled=true suppresses the restored click. The queue marks delivery in progress, so this click stays in the same FIFO turn without re-entering the barrier. Ordinary non-held key events retain browser behavior. Space remains unchanged because this queue does not capture keyup and cannot reproduce its native press/release pairing.

The neutral held-controls fixture covers ordering around viewport presses, cancellation, disabled, aria-disabled, removed, modified, and handler-generated click cases. Receipt: repo tools exec --light bun -- node_modules/vitest/vitest.mjs run <held-controls.test.tsx>, run 20261227T034013577Z-50518-io7p7e, 11 tests passed. A Playwright Chromium oracle in held-keyboard-oracle.ts independently confirmed native Enter clicks, cancelled Enter does not click, and synthetic keydown does not click (run 20261227T034102798Z-78099-fwfctw). It tests browser semantics, not the full React shell. The repo test-file and targeted typecheck MCP calls did not return within the available wait and were terminated; no typecheck result is claimed. No full build was run.

## Trusted input follow-up

Renderer search found no production synthetic Enter caller that expects native button activation; the only production synthetic keydown found outside replay dispatches ContextMenu. Restored activation now requires the original event to be trusted. The focused fixture checks the classifier and verifies synthetic integration without spoofing isTrusted; 12 tests passed (run 20261227T035010757Z-7444-un8cwb). The earlier fixture receipt predates the trust condition: its cancellation and availability cases do not by themselves validate the trusted activation path. The Chromium oracle establishes native semantics but does not mount the React shell; trusted end-to-end replay remains for the browser smoke to verify.

The production React hook and its real input barrier were bundled into a small local Chromium harness. Trusted Enter queued before settlement and clicked once after it. An explicit handler cancellation, an unavailable button at delivery, and synthetic input emitted no click, while a later direct Enter worked (`20261227T035152996Z-62061-yhv8wz`). The retained harness source is `🧪️held-controls-react-browser.ts`; generated files were deleted. The full Rewriting browser flow still requires a release candidate.

## Renderer linkage follow-up

Pointer lane had orphan release/watch metadata referring to absent modules, with no producer or consumer in renderer; removed both. The focused stalled-lane test then exposed the existing mismatch between the dynamic overflow callback and the shared string-only port; the port now evaluates either form. Newest and path-preserving modes pass, along with existing path vectors: 5 tests (20261227T040141064Z-74725-2twd4y). Earlier test runs used the wrong runner or exposed the overflow mismatch; no release build was run.

Restored the six missing Tree chrome and window utility exports using existing layout and viewport constraints. Neutral utility-start cases pass (20261227T040413763Z-6142-f3ggy0), and Tree row reuse passes under jsdom (20261227T040345621Z-82760-4crjol). Visual layout and utility default remain inferred and unverified in a browser. React entry linkage at 20261227T040303181Z-47753-pihvxi resolved these six and the pointer-lane imports but still reported 16 World3d/infinite missing paths assigned to another worker; the renderer link is not yet complete.

## Canvas metadata and chrome leading

Restored leading navbar measurement subscription, publication, and top-left panel clearance. Focused clearance test failed before implementation (20261227T041801122Z-62744-vkydvo) and passed afterward (20261227T041824104Z-64817-kwb00n). Canvas metadata reads role=meta records and tolerates invalid input; its focused test failed on missing module (20261227T041858862Z-68052-55tmlz) and passed (20261227T041910782Z-69071-4jvpv0). The complete Panel integration and browser visuals are not verified. Canvas type-ahead and empty-hint remain absent: no local implementation or metadata contract was found, and a stub would silently discard user input or hide guidance. React link remains incomplete.

## Held command

Restored the held-command module. The draw nudge receiver defines hold=step/commit/cancel and times; the host serializes sends, gathers pending repeats, commits on matching key release or a new command, and cancels on request. Declared commands are classified once per key press; CommandDefinition has no explicit repeat policy, so this classification is inferred. Focused test red on missing module 20261227T042417348Z-84776-udr5b7 and green 20261227T042440214Z-85546-q2fo4p (2 tests). Guest end-to-end integration and full renderer link were not run.

## Canvas type-ahead

Draw publishes textAhead=true for text utility. The new hook arms on a primary canvas press, captures focused-surface printable keydowns and Backspace, transfers the buffer once to the editor, and offers delayed editable recovery, wait, copy and Escape. Focused jsdom checks failed before module creation (20261227T042538078Z-87958-bsnk2r) and pass two cases afterward (20261227T042650294Z-90479-1nd13m), including delayed recovery and discard. Actual browser/guest delivery, IME/composed input, clipboard permission failure, and the 65536-character boundary are not verified; composition currently passes through and additional input at the boundary is not captured. Full renderer link remains unverified.

## Tool choice and lost gesture

Restored host-local choice chronology and lost-drawing watches from live callers. A later choice rejects an older release answer for that window; watched drawing releases report a fault or missing history once. Host-only symbol metadata is again carried by the pointer lane, now that live producers and consumers exist. Pen and shapePolygon are excluded because they create multi-step drafts. Red missing-module run 20261227T042953049Z-98080-jlz51g; focused tests pass 8/8 at 20261227T043201856Z-5034-iqf7tc. The one-second history-publication wait, choice chronology and host-symbol propagation beyond pointer-lane were inferred; end-to-end gesture and app-transition behavior are not verified. Full renderer link is not claimed.
