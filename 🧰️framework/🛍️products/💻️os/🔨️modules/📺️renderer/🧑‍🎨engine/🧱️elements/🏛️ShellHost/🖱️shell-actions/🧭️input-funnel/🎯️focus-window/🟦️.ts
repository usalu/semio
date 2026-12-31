import type { InputCommitReceiptV1, InputDiagnosticV1, InputDraftDispositionV1, InputOutcomeV1, InputRefusalReasonV1, ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { focusWindowArgsV1 } from "../../../🎯️focus-window/🟦️.ts";
import { applyFocusWindowV1 } from "../../../🎯️focus-window/application.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";

/** 🎯️ The `focusWindow` input: {@link applyFocusWindowV1} on the focused program. */
export function handleFocusWindowAction({ action, session, core, refuse, applied }: {
  readonly action: ShellInputActionV1;
  readonly session: NonNullable<ShellCoreAfterShellUriAndDocuments["session"]>;
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}): InputOutcomeV1 {
  const args = focusWindowArgsV1(action.args);
  if (args === null) return refuse("view-state-unresolved", "focusWindow needs the argument windowKindId");
  const outcome = applyFocusWindowV1({ core, session, spawnedId: core.focusedProgram?.spawnedId ?? null, windowKindId: args.windowKindId, fallback: args.fallback });
  return outcome.outcome === "refused" ? refuse(outcome.reason, outcome.detail, outcome.notified) : applied();
}
