/** 🗨️ The gateway's `ui_dialog_open` as the shell's real chrome sees it: the `openDialog` `ShellCommand` is admitted only when the focused app declared that dialog, and its seed arguments are a plain object or nothing. The faults are stable ids the gateway relays verbatim, so an agent learns WHY nothing opened.
 *
 * 📖️ Gateway side: `🌉️mcp/🖥️ui/🦀️.rs` (`ui_dialog_open`). */
import type { ShellCommand } from "@semio-tech/framework/shell";

export type AgentDialogSessionV1 = Readonly<{ app: Readonly<{ dialogs?: readonly Readonly<{ id: string }>[] }> }>;

export type AgentDialogPlanV1 = Readonly<{ ok: true; dialogId: string; seedArgs: Readonly<Record<string, unknown>> | undefined }> | Readonly<{ ok: false; fault: string }>;

/** 🧭️ Plans one `openDialog`: the dialog and its seed, or the fault that refuses it. */
export function planAgentOpenDialogV1(session: AgentDialogSessionV1 | null, command: Extract<ShellCommand, { type: "openDialog" }>): AgentDialogPlanV1 {
  if (session === null) return { ok: false, fault: "dialog.no-session" };
  if (!session.app.dialogs?.some((entry) => entry.id === command.dialogId)) return { ok: false, fault: `dialog.unknown:${command.dialogId}` };
  const seed = command.seedArgs;
  if (seed === null || seed === undefined) return { ok: true, dialogId: command.dialogId, seedArgs: undefined };
  if (typeof seed !== "object" || Array.isArray(seed)) return { ok: false, fault: "dialog.seed-invalid" };
  return { ok: true, dialogId: command.dialogId, seedArgs: seed as Readonly<Record<string, unknown>> };
}
