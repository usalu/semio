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

describe("openDialog answer", () => {
  for (const entry of fixture.cases) test(`${entry.name} (answer frame)`, async () => {
    const executed: string[] = [];
    const port = {
      observe: createDefaultShellState,
      execute: (command: { type: string }) => {
        const plan = planAgentOpenDialogV1(sessionOf(entry.declared), command as never);
        if (!plan.ok) return plan.fault;
        executed.push(plan.dialogId);
        return null;
      },
    };
    const { resultFrame } = await applyInboundShellCommand(port, 9n, encodeJsonPayload(entry.shellCommand));
    expect(resultFrame).toEqual({ variant: "shellCommandResult", inReplyTo: 9n, ok: entry.plan.ok, fault: entry.plan.ok ? null : (entry.plan as { fault: string }).fault });
    expect(executed.length).toBe(entry.plan.ok ? 1 : 0);
  });
});
