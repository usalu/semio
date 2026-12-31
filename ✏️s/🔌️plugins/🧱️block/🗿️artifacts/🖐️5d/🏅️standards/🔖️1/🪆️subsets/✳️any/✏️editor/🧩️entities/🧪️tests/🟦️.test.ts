import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Vector3 } from "three";
import law from "./🧫️fixtures/🔣️.json" with { type: "json" };

const editor = resolve(import.meta.dirname, "../..");
const read = (path: string) => readFileSync(resolve(editor, path), "utf8");
const app = read("🦀️.rs");
const inspector = read("📌️panels/🔍️inspection/🦀️.rs");
const board = read("🎭️modes/✏️edit/🪟️windows/📋️board/🦀️.rs");

const targets = (ids: readonly string[], prefix: string) => new Set(ids.filter((id) => id.startsWith(prefix)).map((id) => id.slice(prefix.length)));
const vector = (text: string) => text.split(/[\s,;]+/).filter(Boolean).map(Number);
const nextId = (taken: Set<string>, prefix: string) => {
  let index = taken.size;
  while (taken.has(`${prefix}${index}`)) index += 1;
  taken.add(`${prefix}${index}`);
  return `${prefix}${index}`;
};

test("the framing covers the part body and every grip marker", () => {
  const { partRadius, grips } = law.document;
  const handleShare = 0.04;
  const half = handleShare * 2 * partRadius;
  const xs = [-partRadius, partRadius];
  const ys = [-partRadius, partRadius];
  for (const grip of grips) {
    const [x, y] = [grip.radius * Math.cos(grip.angle), grip.radius * Math.sin(grip.angle)];
    xs.push(x - half, x + half);
    ys.push(y - half, y + half);
  }
  [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)].forEach((value, index) => expect(value).toBeCloseTo(law.framingBounds[index]!, 9));
});

test("deleting a grip kind takes its grips with it", () => {
  for (const row of law.delete) {
    const grips = targets(row.ids, "grip:");
    const kinds = targets(row.ids, "gripKind:");
    expect(law.document.grips.filter((grip) => !grips.has(grip.id) && !kinds.has(grip.gripKind)).map((grip) => grip.id)).toEqual(row.grips);
    expect(law.document.gripKinds.filter((kind) => !kinds.has(kind.id)).map((kind) => kind.id)).toEqual(row.gripKinds);
  }
});

test("created entities take the first unused numbered id", () => {
  for (const row of law.create) {
    const grips = new Set(law.document.grips.map((grip) => grip.id));
    const kinds = new Set(law.document.gripKinds.map((kind) => kind.id));
    const newKinds = row.verb === "duplicate" ? [...targets(row.ids, "gripKind:")].map(() => nextId(kinds, "grip-kind-")) : [];
    const sources = row.verb === "grip" ? [""] : [...targets(row.ids, "grip:")];
    expect(sources.map(() => nextId(grips, "grip-"))).toEqual(row.grips);
    expect(newKinds).toEqual(row.gripKinds);
  }
});

test("localized vectors match Intl decimal formatting", () => {
  const decimal = new Intl.NumberFormat("de-DE", { useGrouping: false, maximumFractionDigits: 8 });
  for (const row of law.vectors) {
    const semicolon = row.text.includes(";");
    const pieces = semicolon ? row.text.split(";") : row.text.includes(",") ? row.text.split(",") : row.text.trim().split(/\s+/u);
    const syntax = /^[+-]?(?:\d+(?:[.,]\d*)?|[.,]\d+)(?:[eE][+-]?\d+)?$/u;
    const values = pieces.map(piece => piece.trim()).map(piece => syntax.test(piece) && (semicolon || !piece.includes(",")) ? Number(piece.replace(",", ".")) : NaN);
    const actual = values.length === 3 && values.every(Number.isFinite) && (row.field !== "direction" || values.some(value => value !== 0)) ? values : null;
    expect(actual, row.text).toEqual(row.expected);
    if (row.expected !== null && semicolon && row.text.includes(",")) expect(row.text.split(";").map(value => value.trim())).toEqual(row.expected.map(value => decimal.format(value)));
  }
});

test("patch refusals follow the field rules", () => {
  const code = (row: (typeof law.patch)[number]) => {
    const known = row.entity === "grip" ? law.document.grips : law.document.gripKinds;
    if (!known.some((entry) => entry.id === row.id)) return "block5d.target.missing";
    const invalid = "block5d.patch.invalid-value";
    switch (row.field) {
      case "angle": return Number.isFinite(Number(row.value)) ? null : invalid;
      case "position": return vector(row.value).length === 3 ? null : invalid;
      case "direction": return vector(row.value).length === 3 && vector(row.value).some((axis) => axis !== 0) ? null : invalid;
      case "radius3d": return Number(row.value) > 0 ? null : invalid;
      case "gripKind": return law.document.gripKinds.some((kind) => kind.id === row.value) ? null : invalid;
      case "color": return Bun.color(row.value, "hex") ? null : invalid;
      default: return "block5d.patch.unknown-field";
    }
  };
  for (const row of law.patch) expect(code(row)).toBe(row.refusal);
});

test("a drag or turn matches three.js about the selection centre", () => {
  const spatial = (id: string) => new Vector3(law.document.grips.findIndex((grip) => grip.id === id), 0, 0);
  const planar = (grip: (typeof law.document.grips)[number]) => new Vector3(grip.radius * Math.cos(grip.angle), grip.radius * Math.sin(grip.angle), 0);
  for (const row of law.transform) {
    const ids = targets(row.ids, "grip:");
    const kinds = targets(row.ids, "gripKind:");
    const picked = law.document.grips.filter((grip) => ids.has(grip.id) || kinds.has(grip.gripKind));
    expect(picked.map((grip) => grip.id)).toEqual(row.expected.map((grip) => grip.id));
    const plan = row.mode === "";
    const points = picked.map((grip) => (plan ? planar(grip) : spatial(grip.id)));
    const centre = points.reduce((sum, point) => sum.add(point), new Vector3()).divideScalar(points.length);
    const axis = row.operation === "rotate" ? new Vector3(...(row.axis as [number, number, number])).normalize() : new Vector3(0, 0, 1);
    points.forEach((point, index) => {
      const moved = row.operation === "translate" ? point.clone().add(new Vector3(...(row.delta as [number, number, number]))) : point.clone().sub(centre).applyAxisAngle(axis, row.angle!).add(centre);
      const expected = row.expected[index]!;
      const source = picked[index]!;
      const pose = plan ? planar({ ...source, angle: expected.angle, radius: expected.radius }) : new Vector3(...(expected.position as [number, number, number]));
      expect(pose.distanceTo(moved)).toBeLessThan(1e-7);
      const direction = new Vector3(0, 0, 1);
      if (!plan && row.operation === "rotate") direction.applyAxisAngle(axis, row.angle!);
      expect(new Vector3(...(expected.direction as [number, number, number])).distanceTo(direction)).toBeLessThan(1e-7);
      if (plan) expect(expected.position).toEqual(spatial(source.id).toArray());
      else expect([expected.angle, expected.radius]).toEqual([source.angle, source.radius]);
    });
  }
});

test("every editor command is reachable through the surfaces the law names", () => {
  const roster = app.match(/BLOCK5D_RETAINED_TOOL_IDS: &\[&str\] = &\[([^\]]*)\]/)![1]!;
  const ids = [...roster.matchAll(/"([^"]+)"/g)].map((match) => match[1]!);
  expect(ids.toSorted()).toEqual(Object.keys(law.surfaces).toSorted());
  const menu = app.slice(app.indexOf("fn block5d_context_menu"), app.indexOf("//#endregion 🔖️Constants"));
  const declaration = (id: string) => app.split("\n").find((line) => new RegExp(`\\.(app_command\\("${id}"|command\\(CommandDefinition::\\w+\\("${id}")`).test(line)) ?? "";
  const reaches: Record<string, (id: string) => boolean> = {
    palette: (id) => declaration(id) !== "" && !declaration(id).includes("with_in_palette(false)"),
    menu: (id) => menu.includes(`command("${id}")`),
    shortcut: (id) => new RegExp(`\\.keybinding\\("[^"]+", "${id}"\\)`).test(app),
    inspector: (id) => inspector.includes(`"${id}"`),
    emptyState: (id) => board.includes(`"action": "${id}"`),
    window: (id) => app.includes(`ActionDefinition::new("${id}"`),
    agent: (id) => declaration(id).includes("with_in_palette(false)") && app.includes(`.action_describe("${id}"`),
  };
  for (const [id, surfaces] of Object.entries(law.surfaces)) {
    for (const surface of surfaces) expect([id, surface, reaches[surface]!(id)]).toEqual([id, surface, true]);
  }
});
