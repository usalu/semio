# Program-dispatch drift — 13:39 UTC

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` is hand-carried. Prior captured live SHA-256 `c19c79e605d6bceef2cf4dbbc5e9dc7c01290ab0015031431a172ba8794b58fe`; current live SHA-256 `7320d8561c823bce86e19049a3b151f344a3a0d7fc42e375114c14135b76723a`; reviewed overlay SHA-256 `8d62d3e896404e6a492eccb3c122f8e66662b044a7c9fbbf41fe7d1c4e3d07dd`; proposed SHA-256 `6949edae149b684478050ac6117c34fc24d2d1f3d48e9641d8015d0ea27decc2`.

Removing only the two scope additions from current live reproduces the complete prior live hash. Preserve both concurrent scoped operation tasks along with overlay refusal handling and overtaken-background behavior. The live task function requires scope in both call sites.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts
@@ -14,11 +14,12 @@
 import { type ShellDialogOriginV1 } from "../../../🗨️dialog-origin/🟦️.ts";
 import { type ActionDispatchLifecycleV1, SemioFaultError, SURFACE_FAULT_CODES, resolveUiDirtyScope, hostArmedViewContext } from "@semio-tech/framework";
 import { programHistoryKeyV1, programHistoryProjectionV1 } from "../../../🪟️spawned-program/🟦️.ts";
-import { causalOrderKeyV1, faultRefusalDetailV1, inputCommitReceiptV1, inputDiagnosticV1, inputActionNotifiesV1, inputOriginNotifiesV1, type InputOriginV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
+import { backgroundWorkOvertakenV1 } from "../../../🏁️operation-settle/🟦️.ts";
+import { causalOrderKeyV1, faultRefusalDetailV1, inputCommitReceiptV1, inputDiagnosticV1, inputActionNotifiesV1, inputOriginNotifiesV1, inputRefusalToldV1, type InputOriginV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
 import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
 import { historyRefreshNeededV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
 import { HISTORY_VERB_CHORDS_V1 } from "../../../⌨️window-scope/🟦️.ts";
-import { dispatchFaultNoticeV1, guestRefusalFaultV1, settledFaultNoticeV1, undeclaredInteractionFaultV1, historyFaultNoticeV1, historyInputDraftDispositionV1, historyOutputNoticeV1, historySilentRefusalOfFaultV1, historySilentRefusalOfOutputV1 } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
+import { appFaultNoticeV1, dispatchFaultNoticeV1, guestRefusalFaultV1, settledFaultNoticeV1, undeclaredInteractionFaultV1, historyFaultNoticeV1, historyInputDraftDispositionV1, historyOutputNoticeV1, historySilentRefusalOfFaultV1, historySilentRefusalOfOutputV1 } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
 import { EMPTY_SHELL_HISTORY_PROJECTION_V1, type ShellHistoryProjectionV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
 import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";
 import historyLabels from "./🔣️.json" with { type: "json" };
@@ -359,7 +360,9 @@
       core.showTransientNotice(historyNotice.text, historyNotice.kind, historyNotice.code);
       outcome = refuse("dispatch-failed", faultRefusalDetailV1(historyNotice.code, (actionError as SemioFaultError).fault.message), true, diagnostic, draftDisposition);
     } else if (appNotice !== null) {
-      if (inputOriginNotifiesV1(entry.provenance.origin)) core.showTransientNotice(appNotice.text, appNotice.kind, appNotice.code);
+      const fault = (actionError as SemioFaultError).fault;
+      const overtakenGesture = !inputOriginNotifiesV1(entry.provenance.origin) && backgroundWorkOvertakenV1(fault.code);
+      if (!overtakenGesture && inputRefusalToldV1(entry, appNotice.code, appFaultNoticeV1(fault, targetSession.app, uiTerminologyRef.current) !== null)) core.showTransientNotice(appNotice.text, appNotice.kind, appNotice.code);
       outcome = refuse("dispatch-failed", faultRefusalDetailV1(appNotice.code, (actionError as SemioFaultError).fault.message), true, diagnostic);
     } else if (dropForSealedInstance(plugin, targetSession, "action failure", action.action)) {
       outcome = refuse("instance-sealed", `${targetSession.pluginId}#${targetSession.instanceId}`);
```
