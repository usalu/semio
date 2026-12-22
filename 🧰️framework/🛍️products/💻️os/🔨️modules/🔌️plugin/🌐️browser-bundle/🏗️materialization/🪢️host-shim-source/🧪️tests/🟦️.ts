/** 🪢️ The generated browser host shim answers every shared vector; its Rust twin (`../🦀️.rs`) runs the same file, so the
 * native test host and the browser host cannot drift apart. */
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, test } from "bun:test";
import vectors from "./🔣️.json" with { type: "json" };
import { hostShimSource } from "../🟦️.ts";

type Turn = (typeof vectors)["turn"];
type Host = Record<string, (...args: unknown[]) => unknown>;

async function shimModule(): Promise<{ createActorHost: (actorId: string, generation: bigint) => Host; done: () => void }> {
  const directory = mkdtempSync(join(tmpdir(), "host-shim-"));
  const file = join(directory, "shim.mjs");
  writeFileSync(file, hostShimSource());
  return { ...(await import(pathToFileURL(file).href)), done: () => rmSync(directory, { recursive: true, force: true }) };
}

const original = (turn: Turn) => ({ deadlineUs: BigInt(turn.deadlineUs), cancelled: turn.cancelled, input: { grant: { maximumCapacityBytes: turn.maximumCapacityBytes, maximumItems: turn.maximumItems } } });
const refusal = (run: () => unknown): string => { try { run(); return "ok"; } catch (error) { return (error as Error).message; } };
const plain = (value: unknown): unknown => typeof value === "bigint" ? Number(value) : value === undefined ? null : value;

describe("generated browser host shim", () => {
  for (const row of vectors.cases) test(row.name, async () => {
    const { createActorHost, done } = await shimModule();
    try {
      const host = createActorHost("fem#1", 1n);
      let index = 0;
      host.__bindOriginalClock!(() => BigInt(row.clock[Math.min(index++, row.clock.length - 1)]!));
      const turn = original(("turn" in row ? row.turn : vectors.turn) as Turn);
      for (const step of row.steps) {
        const args = ("args" in step ? step.args : []) as unknown[];
        const big = args.map((value) => typeof value === "number" ? BigInt(value) : value);
        let actual: unknown;
        switch (step.call) {
          case "checkout": actual = refusal(() => host.__checkoutOriginal!(turn)); break;
          case "return": actual = refusal(() => host.__returnOriginal!(turn)); break;
          case "operationBegin": try { actual = { ok: Number(host.operationBegin!()) }; } catch (code) { actual = { err: code }; } break;
          case "log": host.log!(...args); actual = "ok"; break;
          case "takeActorFault": actual = plain(host.__takeActorFault!()); break;
          default: actual = plain(host[step.call]!(...big));
        }
        expect(actual, `${row.name} — ${step.call}`).toEqual(step.expect);
      }
    } finally { done(); }
  });
});

test("post-apply context remains absent without protected authority", async () => {
  const { createActorHost, done } = await shimModule();
  try {
    const host = createActorHost("describe-probe", 1n);
    expect(host.postApplyEdgeContext!(0)).toBe(-1);
    expect(host.postApplyEdgeContext!(0xffffffff)).toBe(-1);
    host.__bindOriginalClock!(() => 1n);
    const turn = original(vectors.turn);
    host.__checkoutOriginal!(turn);
    expect(host.postApplyEdgeContext!(0)).toBe(-1);
    host.__returnOriginal!(turn);
  } finally { done(); }
});
