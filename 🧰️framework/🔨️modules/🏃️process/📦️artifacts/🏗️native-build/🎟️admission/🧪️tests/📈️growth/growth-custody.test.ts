import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { awaitGrantGrowthV1 } from "../../🌱️growth-port/🧾️settlement/🟦️.ts";
import type { GrantGrowthPortV1 } from "../../🟦️.ts";

type Answer = Awaited<ReturnType<GrantGrowthPortV1["acquire"]>>;
type Case = Readonly<{
  name: string;
  first: "grant" | "pre-cancel" | "cancel" | "timeout" | "authentication";
  laterCancel?: boolean;
  lateGrant?: boolean;
  expected: "granted" | "cancelled" | "timeout" | "authentication";
  calls: number;
  released: number;
  portAborted: boolean;
}>;

const { cases } = JSON.parse(readFileSync(new URL("./growth-custody.json", import.meta.url), "utf8")) as { cases: Case[] };

for (const row of cases) test(row.name, async () => {
  const owner = new AbortController();
  const watchdog = setTimeout(() => owner.abort(), 150);
  let calls = 0, released = 0, portSignal: AbortSignal | undefined;
  const grant = { granted: true as const, release: () => { released++; } };
  let reply!: (answer: Answer) => void;
  const pending = new Promise<Answer>(resolve => { reply = resolve; });
  try {
    if (row.first === "pre-cancel") owner.abort();
    const waiting = awaitGrantGrowthV1(owner.signal, row.first === "timeout" ? 5 : 5000, signal => {
      calls++;
      portSignal = signal;
      return pending;
    });
    if (row.first === "cancel") owner.abort();
    if (row.first === "grant") reply(grant);
    if (row.first === "authentication") reply({ granted: false, reason: "authentication" });
    const answer = await waiting;
    if (row.laterCancel) owner.abort();
    if (row.lateGrant) reply(grant);
    await setImmediate();
    assert.equal(answer.granted ? "granted" : answer.reason, row.expected);
    assert.equal(calls, row.calls);
    assert.equal(released, row.released);
    assert.equal(portSignal?.aborted === true, row.portAborted);
    if (answer.granted) {
      answer.release();
      assert.equal(released, 1);
    }
  } finally {
    clearTimeout(watchdog);
  }
});
