/** 🎓️ Independent oracle for the Process3D stock tour: validates the recording against a JSON schema, recomputes UI composition, camera interpolation, slices and structural validity with plain arithmetic, and replays the recorded stock resize on a toy document, so the native engine and this file agree on one language-agnostic fixture. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { cloneDeep, flatMap, isEqual, set, sortBy, uniq } from "lodash";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🎓️tutorial-stock-tour.json", import.meta.url), "utf8"));
const definition = fixture.definition;

const label = { type: "object", required: ["native", "reuse"], properties: { native: { type: "object", required: ["en", "de"] }, reuse: { type: "object", required: ["en", "de"] } } };
const schema = {
  type: "object",
  required: ["definition", "baseWidth", "ui", "cameras", "slices", "invalid", "malformed"],
  properties: {
    definition: {
      type: "object",
      required: ["id", "title", "durationMs", "base", "tracks"],
      properties: {
        id: { type: "string", minLength: 1 },
        title: label,
        durationMs: { type: "integer", minimum: 1 },
        chapters: { type: "array", items: { type: "object", required: ["id", "at", "title"], properties: { id: { type: "string" }, at: { type: "integer", minimum: 0 }, title: label } } },
        tracks: { type: "object", properties: { ui: { type: "array" }, document: { type: "array" }, camera: { type: "array" } } },
      },
    },
    slices: { type: "array", minItems: 4, items: { type: "object", required: ["from", "to", "forward", "uiKinds", "documentAt"], additionalProperties: false, properties: { from: { type: "number" }, to: { type: "number" }, forward: { type: "boolean" }, uiKinds: { type: "array", items: { type: "string" } }, documentAt: { type: "array", items: { type: "integer" } } } } },
    invalid: { type: "array", minItems: 4, items: { type: "object", required: ["name", "path", "value"] } },
    malformed: { type: "array", minItems: 4, items: { type: "object", required: ["name", "path", "value"] } },
  },
};

type Ui = { mode?: string; tool?: string; tabs: Record<string, string> };
const toUi = (snapshot: any): Ui => ({ mode: snapshot.activeModeId, tool: snapshot.activeToolId, tabs: { ...(snapshot.activePanelTabByGroup ?? {}) } });
const applyChange = (ui: Ui, change: any): Ui => {
  const next = cloneDeep(ui);
  if (change.kind === "panelTab") {
    if (change.tabId === undefined || change.tabId === null) delete next.tabs[change.group];
    else next.tabs[change.group] = change.tabId;
  } else if (change.kind === "activeTool") next.tool = change.id ?? undefined;
  else if (change.kind === "activeMode") next.mode = change.id;
  return next;
};
const composeUi = (at: number): Ui => {
  let state = toUi(definition.base.ui);
  let deltas: any[] = [];
  for (const key of definition.tracks.ui) {
    if (key.at > at) break;
    if (key.sample.kind === "snapshot") {
      state = toUi(key.sample.state);
      deltas = [];
    } else deltas.push(...key.sample.changes);
  }
  return deltas.reduce(applyChange, state);
};

const cameraAt = (at: number): number[] => {
  const keys = sortBy([...definition.base.cameras, ...definition.tracks.camera].filter((key: any) => key.windowId === "main"), "at");
  if (at <= keys[0].at) return keys[0].camera.position;
  for (let index = 1; index < keys.length; index += 1) {
    if (at <= keys[index].at) {
      const [from, to] = [keys[index - 1], keys[index]];
      const ratio = Math.min(1, Math.max(0, (at - from.at) / Math.max(1, to.at - from.at)));
      return from.camera.position.map((value: number, axis: number) => value + (to.camera.position[axis] - value) * ratio);
    }
  }
  return keys[keys.length - 1].camera.position;
};

const slice = (from: number, to: number) => {
  const forward = to >= from;
  const [lo, hi] = forward ? [from, to] : [to, from];
  const inside = (at: number) => at > lo && at <= hi;
  let ui = flatMap(definition.tracks.ui.filter((key: any) => inside(key.at) && key.sample.kind === "delta"), (key: any) => key.sample.changes.map((change: any) => change.kind));
  let document = definition.tracks.document.filter((entry: any) => inside(entry.at)).map((entry: any) => entry.at);
  if (!forward) {
    ui = [...ui].reverse();
    document = [...document].reverse();
  }
  return { forward, ui, document };
};

const valid = (candidate: any): boolean => {
  const tracks = [candidate.chapters ?? [], candidate.tracks.ui ?? [], candidate.tracks.document ?? [], candidate.tracks.camera ?? [], candidate.tracks.events ?? [], candidate.tracks.narration ?? []];
  for (const track of tracks) {
    for (let index = 0; index < track.length; index += 1) {
      if (track[index].at > candidate.durationMs) return false;
      if (index > 0 && track[index].at < track[index - 1].at) return false;
    }
  }
  const ids = (candidate.chapters ?? []).map((chapter: any) => chapter.id);
  return uniq(ids).length === ids.length && (candidate.base.cameras ?? []).every((key: any) => key.at === 0);
};

test("the tutorial fixture conforms to its schema", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(valid(definition)).toBe(true);
});

test("the UI state composes at every probed playhead", () => {
  for (const row of fixture.ui) {
    const state = composeUi(row.at);
    expect(state.tabs, `tabs at ${row.at}`).toEqual(row.panelTabs);
    expect(state.tool ?? null, `tool at ${row.at}`).toBe(row.activeTool);
    expect(state.mode, `mode at ${row.at}`).toBe(row.activeMode);
  }
});

test("the camera interpolates linearly and holds at both ends", () => {
  for (const row of fixture.cameras) {
    const pose = cameraAt(row.at);
    pose.forEach((value, axis) => expect(Math.abs(value - row.position[axis]), `camera ${row.at}`).toBeLessThan(1e-9));
  }
  expect(cameraAt(-50)).toEqual(definition.base.cameras[0].camera.position);
});

test("slices cross entries half-open at the origin and reverse when scrubbing backward", () => {
  for (const row of fixture.slices) {
    const actual = slice(row.from, row.to);
    expect(actual.forward, JSON.stringify(row)).toBe(row.forward);
    expect(actual.ui, JSON.stringify(row)).toEqual(row.uiKinds);
    expect(actual.document, JSON.stringify(row)).toEqual(row.documentAt);
  }
  for (const [from, to] of [[0, 1500], [600, 3200], [0, 4000], [1200, 2800]]) {
    const forward = slice(from, to);
    const backward = slice(to, from);
    expect(backward.ui).toEqual([...forward.ui].reverse());
    expect(backward.document).toEqual([...forward.document].reverse());
  }
});

test("structural violations are refused and malformed shapes are not tours at all", () => {
  for (const row of fixture.invalid) {
    const candidate = cloneDeep(definition);
    set(candidate, row.path, row.value);
    expect(valid(candidate), row.name).toBe(false);
  }
  for (const row of fixture.malformed) {
    const candidate = cloneDeep(definition);
    set(candidate, row.path, row.value);
    const validate = new Ajv({ strict: false }).compile({
      type: "object",
      required: ["durationMs", "tracks"],
      properties: {
        durationMs: { type: "integer" },
        tracks: {
          type: "object",
          properties: {
            ui: { type: "array", items: { type: "object", properties: { at: { type: "integer", minimum: 0 }, sample: { oneOf: [{ type: "object", properties: { kind: { const: "snapshot" } } }, { type: "object", properties: { kind: { const: "delta" }, changes: { type: "array", items: { type: "object", properties: { kind: { enum: ["activeMode", "focusedWindow", "activeUtility", "activeTool", "layout", "panelTab", "panelState", "selection", "dialog", "treeExpansion", "commandPanel"] } } } } } }] } } } },
            document: { type: "array", items: { type: "object", properties: { at: { type: "integer", minimum: 0 } } } },
            camera: { type: "array", items: { type: "object", properties: { camera: { type: "object", properties: { kind: { enum: ["orbit", "canvas"] } } } } } },
          },
        },
      },
    });
    expect(validate(candidate), row.name).toBe(false);
  }
});

test("the recorded edit resizes the stock forwards and restores it backwards", () => {
  const edit = definition.tracks.document[0].kind;
  let stock = { width: fixture.baseWidth };
  const play = (operations: any[]) => operations.forEach((operation) => {
    expect(operation.mutation).toBe("resizeStock");
    expect(operation.size).toBeGreaterThan(0);
    stock = { ...stock, [operation.field]: operation.size };
  });
  play(edit.forwards);
  expect(stock.width).toBe(2);
  play(edit.backwards);
  expect(isEqual(stock, { width: fixture.baseWidth })).toBe(true);
});
