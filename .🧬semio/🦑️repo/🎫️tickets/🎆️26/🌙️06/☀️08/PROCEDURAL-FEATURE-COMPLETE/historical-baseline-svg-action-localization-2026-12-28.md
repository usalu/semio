# Historical baseline Export Drawing: action localization

## What the receipt establishes

The historical baseline-only proof for package 26ba33b3e6430aac has a 30 × 10 painted geometry witness at 52,517 ms and a baseline screenshot without a visible transient notice. The failure JSON records one stage, open Export Drawing, followed 60,052 ms later by a treeitem timeout and the visible completion-unconfirmed notice; its runtime error array is empty. The proof does not record an action ID, start receipt, operation/generation, completion frame or download event. The notice appeared after the baseline screenshot, but concurrent/background input means the receipt alone cannot bind it to this chord.

The authored poc-smoke.mjs:140–177 presses ControlOrMeta+Shift+E and waits for an Export Drawing treeitem. Only after that succeeds and a format is selected does it subscribe to page.waitForEvent(download). Therefore it has no download listener during the shortcut or timeout: the historical receipt proves no verified download, not that no browser download event occurred. A treeitem timeout also does not by itself prove failure to open a form for this chord.

## Current source command and form routes

Generation2d’s ✏️editor/🦀️.rs:208–214 declares exportDocument, labels it Export Drawing, requires format with SVG default, and binds mod+shift+e. Current ShellHost/⌨️window-scope/🟦️.ts:82–90 routes declared app command chords as commands, and ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:314–330 resolves the address and dispatches onAction(addressed) directly, after gesture lanes; it does not open the command form. The 17 current keybinding-route fixture tests passed in the ticket source/mock diagnostic runner (receipt 20261228T141631611Z-35456-7033d1); they establish current routing, not that old 26ba33 has identical source. The observed historical notice remains a real symptom, but the treeitem expectation conflicts with the current direct-shortcut contract.

By contrast, the current palette/menu command search item’s ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx:47–71 selects a staged form for a visible argument and opens Command → category, while ShellHelpers/🎛️command-registry/🟦️.tsx:513–555 renders Format and Execute. The app command eventually invokes the existing retained Generation2d SVG job and download path; no evidence here shows it reached those stages. The framework editable archive command exportArtifactDocument is a different operation and does not prove SVG.

## What can yield this notice today

ShellHost/🎯️input-ledger/🟦️.ts:510 maps completion-unconfirmed to the exact visible English text. For the ordinary plugin program route, program-dispatch/🟦️.ts:285–307 parses a started typed operation and awaits completion; :333 returns completion-unconfirmed when one was started and the completion result is null. createOperationSettleV1 at 🏁️operation-settle/🟦️.ts:240–279 returns null for an aborted signal, duplicate or full waiter slot, or a watchdog; the current watchdog is 30 seconds without qualifying earlier-operation progress (:19–45). It can also return null with no operation, but that route emits completion-unconfirmed only when a started operation exists. The test corpus at engine/🧪️tests/🏁️operation-fault-settle/🔣️.json:32–50 and its test at 🟦️.ts:235–248 demonstrate a started operation with a null completion maps to this refusal.

The direct browser actor route separately returns the same reason when a titled started operation’s terminal watch stalls while its owner remains current (program-dispatch/🟦️.ts:97–128). The special setActiveExample publication branches also emit this reason, but do not describe exportDocument itself. The exact mounted route, start identity, null cause and triggering input of the historical notice are absent; neither the text nor the elapsed 60-second element timeout establishes a particular watchdog, download failure, Flow failure or current-source bug.

## Discriminating next mounted check

On one source-matched selected 2D build, begin a download listener before pressing the shortcut; timestamp the chord, notice and any real download, and verify any downloaded SVG against the baseline. In a separate fresh run, use the actual File/search Export Drawing menu item to stage the format form, register the download listener before Execute, and verify its output independently. Capture the selected app/command address, input sequence and started operation/generation, plus whether the exact completion, page ACK, fault, owner retirement or watchdog occurs, using the existing bounded action/operation tracing. This splits a mistaken form expectation from direct command admission and terminal/download custody without inventing success or retrying an uncertain effect. Do not treat either route as proven by this source audit.

No shipping source, native compiler, external artifact or browser was changed/run for this analysis.
