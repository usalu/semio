/** 🎞️ The browser guest trace: every shared projection vector survives a jco round trip (the native replayer reads the same file), the
 * recorder keeps every export and import call with its outcome in the order the calls began, leaves the bridge-private host doors
 * alone, and marks a trace truncated past its limit; Ajv admits what it records, and its inlined source runs on its own. */
import Ajv from "ajv";
import { describe, expect, test } from "bun:test";
import schema from "../🔣️.json" with { type: "json" };
import vectors from "./🔣️.json" with { type: "json" };
import { GUEST_TRACE_SCHEMA, guestTraceRecorder, guestTraceValue, reviveGuestTraceValue, type GuestTraceValueV1 } from "../🟦️.ts";

const validate = new Ajv({ strict: false, allErrors: true }).compile(schema);
const header = { actorId: "fem#1", activationGeneration: 3n, component: null, wasmSha256: "a".repeat(64) };
const componentError = (payload: unknown) => Object.assign(new Error("component error"), { payload });

describe("guest trace", () => {
  for (const row of vectors.cases) test(`${row.name}: the projection survives a jco round trip`, () => {
    expect(guestTraceValue(reviveGuestTraceValue(row.value as GuestTraceValueV1))).toEqual(row.value as GuestTraceValueV1);
  });

  test("jco values project as the replayer reads them", () => {
    expect(guestTraceValue({ deadlineUs: 5n, bytes: new Uint8Array([0, 1, 2, 255]), floats: new Float32Array([1.5]), absent: undefined, run: () => 1 })).toEqual({ deadlineUs: { $int: "5" }, bytes: { $bytes: "AAEC/w==" }, floats: [1.5], absent: { $none: true } });
    expect(guestTraceValue(Number.NEGATIVE_INFINITY)).toEqual({ $float: "-Infinity" });
  });

  test("bytes project as Node's own base64 across chunk boundaries", () => {
    const bytes = Uint8Array.from({ length: 70_001 }, (_, index) => (index * 7919) % 256);
    expect(guestTraceValue(bytes)).toEqual({ $bytes: Buffer.from(bytes).toString("base64") });
    expect(reviveGuestTraceValue({ $bytes: Buffer.from(bytes).toString("base64") })).toEqual(bytes);
  });

  test("the recorder keeps every call, its outcome and the call order", async () => {
    const recorder = guestTraceRecorder(header, 16);
    const host = recorder.host({ nowMs: () => 5n, __guestFault: () => undefined });
    const raw = { reactor: { poll: async (budget: Uint8Array) => { host.nowMs(); return { fuel: BigInt(budget.length) }; }, fail: async () => { throw componentError({ tag: "authority", val: "work-limit" }); }, boom: () => { throw new Error("unreachable"); } }, version: 3 };
    const guest = recorder.exports(raw);
    const budget = new Uint8Array([1, 2]);
    expect(await guest.reactor.poll(budget)).toEqual({ fuel: 2n });
    budget[0] = 9;
    await expect(guest.reactor.fail()).rejects.toThrow("component error");
    expect(() => guest.reactor.boom()).toThrow("unreachable");
    expect(guest.version).toBe(3);
    expect(host.__guestFault).toBeFunction();
    const trace = recorder.take();
    expect(validate(trace), JSON.stringify(validate.errors)).toBe(true);
    expect(trace.schema).toBe(GUEST_TRACE_SCHEMA);
    expect(trace.activationGeneration).toEqual({ $int: "3" });
    expect(trace.calls.map((call) => [call.seq, call.side, call.interface, call.function, call.outcome])).toEqual([
      [0, "export", "reactor", "poll", { ok: { fuel: { $int: "2" } } }],
      [1, "import", "host", "nowMs", { ok: { $int: "5" } }],
      [2, "export", "reactor", "fail", { err: { tag: "authority", val: "work-limit" } }],
      [3, "export", "reactor", "boom", { trap: "unreachable" }],
    ]);
    expect(trace.calls[0]!.args).toEqual([{ $bytes: "AQI=" }]);
  });

  test("a call still running when the trace is taken is pending, and the limit marks the trace truncated", async () => {
    const recorder = guestTraceRecorder(header, 1);
    const guest = recorder.exports({ jobs: { step: () => new Promise(() => {}), stage: () => 0 } });
    void guest.jobs.step();
    guest.jobs.stage();
    const trace = recorder.take();
    expect(trace.calls).toEqual([{ seq: 0, side: "export", interface: "jobs", function: "step", args: [], outcome: { pending: true } }]);
    expect(trace.truncated).toBe(true);
    expect(validate(trace), JSON.stringify(validate.errors)).toBe(true);
  });

  test("the inlined recorder source runs on its own", () => {
    const inlined = new Function(`const guestTraceValue = ${guestTraceValue.toString()};\nconst guestTraceRecorder = ${guestTraceRecorder.toString()};\nreturn guestTraceRecorder;`)() as typeof guestTraceRecorder;
    const recorder = inlined(header, 4);
    recorder.exports({ codec: { genesis: () => new Uint8Array([7]) } }).codec.genesis();
    expect(recorder.take().calls[0]!.outcome).toEqual({ ok: { $bytes: "Bw==" } });
  });

  test("the schema refuses a trace of another schema or an untyped integer", () => {
    const trace = guestTraceRecorder(header, 4).take();
    expect(validate({ ...trace, schema: "semio.plugin.guest-trace/v2" })).toBe(false);
    expect(validate({ ...trace, activationGeneration: 3 })).toBe(false);
  });
});
