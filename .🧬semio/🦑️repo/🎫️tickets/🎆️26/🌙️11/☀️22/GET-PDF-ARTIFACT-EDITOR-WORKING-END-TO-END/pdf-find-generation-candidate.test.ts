import { describe, expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { hostEffectInvocationV1 } = await import(pathToFileURL(resolve(process.cwd(), "🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts")).href);
const maximum = (1n << 64n) - 1n;
type State = { query: string; matchCase: boolean; generation: bigint; scanned: number };
type Edit = { kind: "set"; query: string } | { kind: "case" };
const initial = (): State => ({ query: "", matchCase: false, generation: 0n, scanned: 0 });

function start(state: State, edit: Edit): State {
  if (state.generation === maximum) throw new RangeError("Find generation exhausted");
  return { query: edit.kind === "set" ? edit.query : state.query, matchCase: edit.kind === "case" ? !state.matchCase : state.matchCase, generation: state.generation + 1n, scanned: state.scanned + 1 };
}

function candidateAction(generation: bigint) {
  if (generation <= 0n || generation > maximum) throw new RangeError("invalid generation");
  return { generation: generation.toString() };
}

function candidateSerialize(args: Record<string, unknown>) {
  const value = args.generation;
  if (typeof value !== "string" || !/^[1-9][0-9]*$/.test(value) || BigInt(value) > maximum) throw new TypeError("invalid generation");
  return JSON.stringify({ generation: value });
}

function continueFind(state: State, serialized: string): State {
  const value = JSON.parse(serialized);
  if (typeof value.generation !== "string" || !/^[1-9][0-9]*$/.test(value.generation) || BigInt(value.generation) > maximum || BigInt(value.generation) !== state.generation) return state;
  return { ...state, scanned: state.scanned + 1 };
}

const scope = { pluginId: "pdf", appId: "reader", modeId: "read", windowKindId: "pdf.view", windowInstanceId: "pdf.view" };
const wire = (generation: bigint) => {
  const invocation = hostEffectInvocationV1(scope, null, "continue-find", { ...candidateAction(generation), windowId: "pdf.view", windowKindId: "pdf.view" }, [{ id: "pdf.view", windowKindId: "pdf.view" }]).invocation;
  return JSON.parse(JSON.stringify(invocation)).arguments;
};

describe("candidate Find epoch and action wire", () => {
  test("A to B to A rejects the old continuation before scan", () => {
    let state = start(initial(), { kind: "set", query: "A" });
    const old = wire(state.generation);
    state = start(state, { kind: "set", query: "B" });
    state = start(state, { kind: "set", query: "A" });
    expect(continueFind(state, candidateSerialize(old))).toEqual(state);
    expect(continueFind(state, candidateSerialize(wire(state.generation))).scanned).toBe(state.scanned + 1);
  });

  test("a case toggle and a repeated identical edit each retire old effects", () => {
    let state = start(initial(), { kind: "set", query: "A" });
    const old = wire(state.generation);
    state = start(state, { kind: "case" });
    expect(state.matchCase).toBe(true);
    expect(continueFind(state, candidateSerialize(old))).toEqual(state);
    const toggled = wire(state.generation);
    state = start(state, { kind: "set", query: "A" });
    expect(continueFind(state, candidateSerialize(toggled))).toEqual(state);
  });

  test("missing, malformed and exhausted epochs fail closed", () => {
    const state = start(initial(), { kind: "set", query: "A" });
    for (const bad of [undefined, "", "0", "01", "-1", "1.0", "18446744073709551616", 1]) {
      expect(() => candidateSerialize({ generation: bad })).toThrow();
      expect(continueFind(state, JSON.stringify({ generation: bad }))).toEqual(state);
    }
    expect(() => start({ ...state, generation: maximum }, { kind: "case" })).toThrow();
  });

  test("acceptance matches an independent SQLite comparison", () => {
    const db = new Database(":memory:");
    const sql = db.query("SELECT CASE WHEN ?1 = ?2 THEN 1 ELSE 0 END AS accepted");
    let state = start(initial(), { kind: "set", query: "A" });
    const epochs = [state.generation];
    state = start(state, { kind: "set", query: "B" }); epochs.push(state.generation);
    state = start(state, { kind: "set", query: "A" }); epochs.push(state.generation);
    state = start(state, { kind: "case" }); epochs.push(state.generation);
    for (const epoch of epochs) {
      const expected = (sql.get(epoch.toString(), state.generation.toString()) as { accepted: number }).accepted === 1;
      const scanned = continueFind(state, candidateSerialize(wire(epoch))).scanned > state.scanned;
      expect(scanned).toBe(expected);
    }
    db.close();
  });
});
