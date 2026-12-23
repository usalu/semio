/** 🧾️ The press ledger, the TypeScript twin of `🦀️.rs`: the shared cases replayed. Oracles: Ajv judges every published value
 * against the schema, lodash derives the bounded list and the oldest press a layer must name. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import takeRight from "lodash/takeRight.js";
import range from "lodash/range.js";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";

type Dispatch = { press?: string | null; layer: string; open?: readonly string[] | null; phase?: string | null };
type Press = { edit: string | null; operation: number | null; attempts: number };
type Layer = { presses: Map<string, Press>; forgot: boolean };
type Published = Record<string, { applied: string[]; refused: string[]; withdrawn: string[]; failed?: string[]; oldest?: string }>;

const CAPACITY = 256;
const ID_BYTES = 64;
const ATTEMPTS = 2;
const UNADMITTED = Number.POSITIVE_INFINITY;

function createLedger() {
  const windows = new Map<string, Map<string, Layer>>();
  const layerOf = (instance: number, window: string, layer: string, press: string) => {
    const bytes = new TextEncoder().encode(press).length;
    if (!bytes || bytes > ID_BYTES || !layer) return undefined;
    const key = JSON.stringify([instance, window]);
    const layers = windows.get(key) ?? new Map<string, Layer>();
    windows.set(key, layers);
    const held = layers.get(layer) ?? { presses: new Map<string, Press>(), forgot: false };
    layers.set(layer, held);
    return held;
  };
  const trim = (held: Layer) => {
    while (held.presses.size > CAPACITY) {
      held.presses.delete(held.presses.keys().next().value!);
      held.forgot = true;
    }
  };
  const over = (operation: number, ended: ReadonlySet<number>) => operation === UNADMITTED || ended.has(operation);
  const admit = (instance: number, window: string, layer: string, press: string, operation: number | null, ended: ReadonlySet<number>) => {
    const held = layerOf(instance, window, layer, press);
    if (!held) return false;
    const known = held.presses.get(press);
    if (known && (known.operation === null || !over(known.operation, ended))) return false;
    held.presses.set(press, { edit: known?.edit ?? null, operation: operation ?? UNADMITTED, attempts: (known?.attempts ?? 0) + 1 });
    trim(held);
    return true;
  };
  const begin = (instance: number, window: string, layer: string, press: string, operation: number, ended: ReadonlySet<number>, history: ReadonlyMap<string, boolean>) => {
    const held = layerOf(instance, window, layer, press);
    if (!held) return true;
    const known = held.presses.get(press);
    const admitted = known?.operation === operation;
    if (known && ((known.edit !== null && history.has(known.edit)) || (!admitted && (known.operation === null ? known.edit !== null : !over(known.operation, ended))))) return false;
    held.presses.set(press, { edit: null, operation, attempts: (known?.attempts ?? 0) + (admitted ? 0 : 1) });
    trim(held);
    return true;
  };
  const record = (instance: number, window: string, layer: string, press: string, edit: string | null) => {
    const held = layerOf(instance, window, layer, press);
    if (!held) return;
    const known = held.presses.get(press);
    if (!known) held.presses.set(press, { edit, operation: null, attempts: 1 });
    else if (edit !== null) known.edit = edit;
    else if (known.edit === null) known.operation = null;
    trim(held);
  };
  const settle = (instance: number, window: string, dispatch: Dispatch, refused: boolean, edit: string | null) => {
    const aborts = dispatch.phase === "abort";
    const press = dispatch.press || (aborts ? dispatch.open?.[0] : undefined);
    if (dispatch.open && !refused && !aborts && dispatch.phase !== "refresh" && press !== dispatch.open[0]) record(instance, window, dispatch.open[1]!, dispatch.open[0]!, null);
    if (!press || (!refused && dispatch.phase === "stream")) return;
    record(instance, window, dispatch.layer || (dispatch.open?.[1] ?? ""), press, refused || aborts ? null : edit);
  };
  const publication = (instance: number, window: string, history: ReadonlyMap<string, boolean>, ended: ReadonlySet<number> = new Set()): Published | null => {
    const published: Published = {};
    for (const [layer, held] of windows.get(JSON.stringify([instance, window])) ?? []) {
      const presses = [...held.presses];
      const shown = (press: Press) => (press.edit === null ? undefined : history.get(press.edit));
      const unpublished = (press: Press) => shown(press) === undefined && press.operation !== null && over(press.operation, ended);
      const ids = (is: (press: Press) => boolean) => presses.filter(([, press]) => is(press)).map(([id]) => id);
      const failed = ids((press) => unpublished(press) && press.attempts < ATTEMPTS);
      const entry = {
        applied: ids((press) => shown(press) === true),
        refused: ids((press) => (press.edit === null && press.operation === null) || (unpublished(press) && press.attempts >= ATTEMPTS)),
        withdrawn: ids((press) => shown(press) === false),
        ...(failed.length ? { failed } : {}),
        ...(held.forgot ? { oldest: presses[0]![0] } : {}),
      };
      if (held.forgot || entry.applied.length || entry.refused.length || entry.withdrawn.length || failed.length) published[layer] = entry;
    }
    return Object.keys(published).length ? published : null;
  };
  return { admit, begin, record, settle, publication };
}

describe("raster press ledger", () => {
  const valid = new Ajv({ strict: false }).compile(schema);

  test.each(fixture.cases.map((row) => [row.name, row] as const))("%s", (_name, row) => {
    const ledger = createLedger();
    const history = new Map<string, boolean>();
    const ended = new Set<number>();
    for (const step of row.steps as Record<string, any>[]) {
      if (step.admit) expect(ledger.admit(step.admit.instance, step.admit.window, step.admit.layer, step.admit.press, step.admit.operation, ended)).toBe(step.admit.watch);
      if (step.begin) expect(ledger.begin(step.begin.instance, step.begin.window, step.begin.layer, step.begin.press, step.begin.operation, ended, history)).toBe(step.begin.runs);
      if (step.end) ended.add(step.end.operation);
      if (step.record) ledger.record(step.record.instance, step.record.window, step.record.layer, step.record.press, step.record.edit);
      if (step.fill) for (const index of range(1, step.fill.count + 1)) ledger.record(step.fill.instance, step.fill.window, step.fill.layer, `${step.fill.prefix}${index}`, null);
      if (step.dispatch) ledger.settle(step.dispatch.instance, step.dispatch.window, step.dispatch, step.dispatch.refused, step.dispatch.edit);
      if (step.history) for (const [edit, shown] of Object.entries(step.history)) history.set(edit, shown as boolean);
      if (step.publish) {
        const published = ledger.publication(step.publish.instance, step.publish.window, history, ended);
        expect(published).toEqual(step.publish.expect);
        if (published) expect(valid(published)).toBe(true);
      }
    }
  });

  test("the bound keeps what lodash takes from the right", () => {
    const ledger = createLedger();
    const presses = range(1, 1001).map((index) => `p${index}`);
    for (const press of presses) ledger.record(1, "composite", "ink", press, null);
    const kept = takeRight(presses, CAPACITY);
    expect(ledger.publication(1, "composite", new Map())).toEqual({ ink: { applied: [], refused: kept, withdrawn: [], oldest: kept[0]! } });
  });

  test("a session is sixteen hex digits", () => {
    const session = new Ajv({ strict: false }).compile(schema.definitions.session);
    expect(["0123456789abcdef", "0123", "0123456789ABCDEF"].map((value) => session(value))).toEqual([true, false, false]);
  });

  test("the schema refuses more than the bound", () => {
    expect(valid({ ink: { applied: range(257).map(String), refused: [], withdrawn: [] } })).toBe(false);
  });
});
