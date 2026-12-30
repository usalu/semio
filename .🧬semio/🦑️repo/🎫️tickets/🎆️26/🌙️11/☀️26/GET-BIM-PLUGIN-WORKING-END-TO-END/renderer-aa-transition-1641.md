# Plan aa renderer rebase

Read-only proposal; verify source hashes and dependencies again before staging.

Neither staged intent has already landed. Program-dispatch can be considered a later behavioral follow-up after the batch: the staged input ledger retains `inputOriginNotifiesV1` used by live and adds `inputRefusalToldV1` used by the proposed version. Until the follow-up, the refusal-notification behavior remains incomplete; the follow-up must be included in the final source cut and tested before release. This is source-level compatibility, not a completed compilation or acceptance result.

Input-views retains the same named exports, but the staged draft acknowledgement, rejected-edit and lifecycle behavior differs materially from live. Dependent staged UI tests may depend on that behavior. A safe independent deferral without a focused staged integration check is not established; keep it with the batch unless that intermediate state is explicitly verified. The two live changes preserved by its rebase are the locale guard and the number-control role placement.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`

Plan aa prior live SHA-256 `7320d8561c823bce86e19049a3b151f344a3a0d7fc42e375114c14135b76723a`; current live SHA-256 `714e7dc0c62541794a98ba59567a653912d7e9625461786bdbfa306095c18ddb`; plan aa proposed SHA-256 `6949edae149b684478050ac6117c34fc24d2d1f3d48e9641d8015d0ea27decc2`; current NEXT SHA-256 `e47252874416196b7ce5d7cf11f511ff4ebebda2395f69b6ae0925e3926122dd`; new proposed SHA-256 `37e44cc1a6cd464a5ed3824f04d35ef9e1c43fba132dec27b203c741746b3c46`. Reversing only the host-ingress imports and early command-address gate from live reproduces aa base exactly. The new placement checks declared command ingress before acquiring typed-operation/source work and preserves the current refusal code. Rebase retains that complete owner change and adds only aa refusal-notification intent. This supersedes the earlier later-invocation check; do not carry that obsolete placement. The staged input ledger provides `inputRefusalToldV1`; apply after its availability and verify the full final cut before release.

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
@@ -364,7 +365,9 @@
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

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`

Plan aa prior live SHA-256 `8c84dfa7764673c0855873cd61fef310205e5dd0a4f86683d8a91b847147a65c`; current live SHA-256 `f68836353d5c8faf8eba2abaecd98047a6634679e2fe12a007583dd082dbdd9e`; plan aa proposed SHA-256 `b2d88fcdd8fdab79358045c7a7ab145f5f6fa4677e065308c2ffc911fe7fa977`; current NEXT SHA-256 `b57e18a1087db106ba0a8756b71053a6bf4532a8675405dff08e3a647b775a7c`; new proposed SHA-256 `b846fce857c149fb70838e164c19300805e075fb32ab42817f05766402025293`. Reversing only the concurrent edits reproduces the exact prior live digest.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx
@@ -78,9 +78,9 @@
 
 //#region 🔖️UiInterpreter
 //#region ComponentRenderers
-type DraftPending = { value: string; raw: string; baseRevision: string | null; cancelled: boolean; settled: boolean; outcome: InputOutcomeV1 | undefined };
+type DraftPending = { value: string; raw: string; base: string; baseRevision: string | null; cancelled: boolean; settled: boolean; outcome: InputOutcomeV1 | undefined };
 type DraftSender = (value: string, active: () => boolean, subscribeActive: (listener: () => void) => () => void) => UiControlCompletion;
-type DraftState = { scope: string; lifetime: object; listeners: Set<() => void>; guard: string; revision: string | null; published: string; draft: string; committed: string; queue: { value: string; publication: string }[]; awaiting: DraftPending | null; busy: boolean; conflicted: boolean; instances: number; renders: Set<() => void>; sender: DraftSender };
+type DraftState = { scope: string; lifetime: object; listeners: Set<() => void>; guard: string; revision: string | null; published: string; draft: string; committed: string; queue: { value: string; publication: string }[]; awaiting: DraftPending | null; sent: string | null; rejected: boolean; busy: boolean; conflicted: boolean; instances: number; renders: Set<() => void>; sender: DraftSender };
 const DRAFT_NO_LIFETIME: object = {};
 /** ⌛️ How long an applied commit may wait to be shown; one an undo or a later edit has overtaken is never shown and must not hold the field. */
 const DRAFT_OVERTAKEN_AFTER_MS = 2500;
@@ -142,7 +142,7 @@
   rerender.current = () => render((value) => value + 1);
   const owner = lifetime ?? DRAFT_NO_LIFETIME;
   const held = useRef<DraftState | null>(null);
-  const state = held.current !== null && held.current.scope === scope && draftContinues(held.current.lifetime, owner) ? moveDraftState(held.current, owner) : draftStateOf(owner, scope, () => ({ scope, lifetime: owner, listeners: new Set<() => void>(), guard, revision, published, draft: published, committed: published, queue: [], awaiting: null, busy: false, conflicted: false, instances: 0, renders: new Set<() => void>(), sender: send }));
+  const state = held.current !== null && held.current.scope === scope && draftContinues(held.current.lifetime, owner) ? moveDraftState(held.current, owner) : draftStateOf(owner, scope, () => ({ scope, lifetime: owner, listeners: new Set<() => void>(), guard, revision, published, draft: published, committed: published, queue: [], awaiting: null, busy: false, sent: null, rejected: false, conflicted: false, instances: 0, renders: new Set<() => void>(), sender: send }));
   held.current = state;
   state.sender = send;
   useEffect(() => {
@@ -160,7 +160,16 @@
   const acknowledge = (): boolean => {
     const pending = state.awaiting;
     if (!pending || !pending.settled) return false;
-    const matches = pending.baseRevision === null ? pending.value === state.published : pending.outcome !== undefined && inputCommitReceiptMatchesPublicationV1(pending.outcome, state.revision);
+    if (pending.baseRevision === null) {
+      const written = pending.outcome?.kind !== "applied" || pending.outcome.commit !== undefined;
+      const shown = !written || state.published !== pending.base || pending.value === state.published;
+      state.awaiting = null;
+      state.sent = shown ? null : pending.raw;
+      state.committed = shown ? state.published : pending.raw;
+      if (shown && state.draft === pending.raw) state.draft = state.published;
+      return true;
+    }
+    const matches = pending.outcome !== undefined && inputCommitReceiptMatchesPublicationV1(pending.outcome, state.revision);
     if (matches) {
       state.awaiting = null;
       state.committed = state.published;
@@ -173,7 +182,7 @@
       if (state.draft === pending.raw) state.draft = state.published;
       return true;
     }
-    if (pending.baseRevision !== null && (!pending.outcome || pending.outcome.kind !== "applied" || !pending.outcome.commit || state.revision !== pending.baseRevision)) state.conflicted = true;
+    if ((!pending.outcome || pending.outcome.kind !== "applied" || !pending.outcome.commit || state.revision !== pending.baseRevision)) state.conflicted = true;
     return false;
   };
   if (state.published !== published || state.guard !== guard || state.revision !== revision) {
@@ -182,7 +191,9 @@
     state.guard = guard;
     state.revision = revision;
     const accepted = acknowledge();
-    if (state.draft === previous && state.queue.length === 0) { state.draft = published; state.committed = published; }
+    const landed = state.sent !== null && previous !== published && state.draft === state.sent;
+    if (previous !== published) state.sent = null;
+    if ((state.draft === previous || landed) && state.queue.length === 0) { state.draft = published; state.committed = published; state.conflicted = false; state.rejected = false; }
     else if (!accepted && !state.awaiting) state.conflicted = state.draft !== published;
   }
   const update = () => { for (const show of [...state.renders]) show(); };
@@ -199,7 +210,7 @@
     try {
       while (state.queue.length > 0 && !state.conflicted && state.awaiting === null) {
         const next = state.queue.shift()!;
-        const pending: DraftPending = { value: next.publication, raw: next.value, baseRevision: state.revision, cancelled: false, settled: false, outcome: undefined };
+        const pending: DraftPending = { value: next.publication, raw: next.value, base: state.published, baseRevision: state.revision, cancelled: false, settled: false, outcome: undefined };
         state.awaiting = pending;
         const outcome = await state.sender(next.value, () => !pending.cancelled, (listener) => { state.listeners.add(listener); return () => { state.listeners.delete(listener); }; });
         if (pending.cancelled) { state.awaiting = null; continue; }
@@ -211,10 +222,17 @@
           state.conflicted = state.draft !== state.published;
           break;
         }
+        if (outcome?.kind === "refused" && state.revision === null) {
+          state.awaiting = null;
+          state.queue = [];
+          state.committed = outcome.retryable ? state.published : next.value;
+          state.conflicted = state.rejected = state.draft !== state.published;
+          break;
+        }
         if (outcome && outcome.kind !== "applied") throw new Error(outcome.kind);
         pending.outcome = outcome || undefined;
         pending.settled = true;
-        if (!acknowledge()) setTimeout(() => overtake(pending), DRAFT_OVERTAKEN_AFTER_MS);
+        if (!acknowledge() && pending.baseRevision !== null) setTimeout(() => overtake(pending), DRAFT_OVERTAKEN_AFTER_MS);
       }
     } catch (error) {
       const cancelled = state.awaiting?.cancelled === true;
@@ -224,12 +242,13 @@
   };
   useEffect(() => { void drain(); });
   return [state.draft, (next) => { state.draft = next; update(); }, (value) => {
+    if (state.rejected && value !== state.committed) { state.conflicted = state.rejected = false; if (value === state.published) state.committed = value; update(); }
     if (state.conflicted || value === state.committed) return;
     if (state.queue.length + Number(state.awaiting !== null) >= INPUT_COMMIT_CAPACITY_V1) { state.queue = []; state.committed = state.published; state.conflicted = true; update(); return; }
     state.committed = value;
     state.queue.push({ value, publication: publication(value) });
     void drain();
-  }, () => { state.queue = []; if (state.awaiting?.settled && state.conflicted) state.awaiting = null; else if (state.awaiting) state.awaiting.cancelled = true; state.draft = state.published; state.committed = state.published; state.conflicted = false; for (const listener of state.listeners) listener(); update(); }, state.conflicted];
+  }, () => { state.queue = []; if (state.awaiting?.settled && state.conflicted) state.awaiting = null; else if (state.awaiting) state.awaiting.cancelled = true; state.draft = state.published; state.committed = state.published; state.sent = null; state.rejected = false; state.conflicted = false; for (const listener of state.listeners) listener(); update(); }, state.conflicted];
 }
 
 /** 📢️ Announces, in the user's language, a refused edit of a control that keeps no draft to show it. */
```
