/** 🧪️ The `openDialog` shell command, planned and admitted against the language-agnostic cases the gateway's Rust tests read too. */
import { describe, expect, test } from "vitest";
import { createDefaultShellState } from "../../../🔗️AgentBridge/🟦️.tsx";
import { applyInboundShellCommand, encodeJsonPayload } from "../../../🔗️AgentBridge/🟢️shared/🟦️.tsx";
import { planAgentOpenDialogV1 } from "../🟦️.ts";
import fixture from "./🧫️cases/🔣️.json";

const sessionOf = (declared: readonly string[] | null) => (declared === null ? null : { app: { dialogs: declared.map((id) => ({ id })) } });

describe("openDialog plan", () => {
  for (const entry of fixture.cases) test(entry.name, () => {
    const plan = planAgentOpenDialogV1(sessionOf(entry.declared), entry.shellCommand as never);
    expect(plan.ok).toBe(entry.plan.ok);
    if (plan.ok) {
      expect(plan.dialogId).toBe(entry.plan.dialogId);
      expect(plan.seedArgs).toEqual((entry.plan as { seedArgs?: unknown }).seedArgs);
    } else expect(plan.fault).toBe((entry.plan as { fault: string }).fault);
  });
});

describe("openDialog admission", () => {
  for (const entry of fixture.cases) test(`${entry.name} (answer frame)`, () => {
    const state = createDefaultShellState();
    const admit = (command: Parameters<typeof planAgentOpenDialogV1>[1] | { type: string }) => {
      if (command.type !== "openDialog") return null;
      const plan = planAgentOpenDialogV1(sessionOf(entry.declared), command as never);
      return plan.ok ? null : plan.fault;
    };
    const { result, resultFrame } = applyInboundShellCommand(state, 9n, encodeJsonPayload(entry.shellCommand), 1000, admit);
    if (entry.plan.ok) {
      expect(resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 9n, ok: true, fault: null });
      expect(result?.ok).toBe(true);
    } else {
      expect(resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 9n, ok: false, fault: (entry.plan as { fault: string }).fault });
      expect(result).toBeNull();
    }
  });

  test("a host without a veto admits every command", () => {
    const { resultFrame } = applyInboundShellCommand(createDefaultShellState(), 1n, encodeJsonPayload({ type: "setSearchOpen", open: true }), 1000);
    expect(resultFrame).toMatchObject({ ok: true });
  });
});
