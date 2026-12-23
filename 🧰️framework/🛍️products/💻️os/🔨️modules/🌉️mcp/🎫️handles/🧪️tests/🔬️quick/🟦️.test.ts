/** 🔮️ Third-party oracle of the idempotency corpus: `fast-json-stable-stringify` decides independently which calls are the same request. */
import { expect, test } from "bun:test";
import stringify from "fast-json-stable-stringify";
import corpus from "./🧾️idempotency.json";

const DAY_MS = 24 * 60 * 60_000;

test("a key replays only the identical request, and only an outcome that settled something", () => {
  for (const { name, steps } of corpus as readonly { name: string; steps: readonly Record<string, any>[] }[]) {
    const retained = new Map<string, { request: string; answer: Record<string, unknown>; expiresMs: number }>();
    let runs = 0;
    for (const step of steps) {
      const { idempotencyKey, approvalHandle: _, ...rest } = step.arguments;
      const request = stringify([step.tool, rest]);
      let known = retained.get(idempotencyKey);
      if (known && known.expiresMs <= step.atMs) known = undefined;
      let answer: Record<string, unknown>;
      if (known && known.request !== request) answer = { error: "INPUT_INVALID", reason: "idempotencyKeyReused" };
      else if (known) answer = "value" in known.answer ? { ...known.answer, replayed: true } : known.answer;
      else {
        runs += 1;
        answer = step.fails ? { error: step.fails, reason: null } : { value: runs, replayed: false };
        if (!step.fails || step.fails === "COMPENSATION_FAILED" || step.details?.outcome === "unknown") retained.set(idempotencyKey, { request, answer, expiresMs: step.atMs + DAY_MS });
      }
      expect([name, step.atMs, answer, runs]).toEqual([name, step.atMs, step.answers, step.runs]);
    }
  }
});
