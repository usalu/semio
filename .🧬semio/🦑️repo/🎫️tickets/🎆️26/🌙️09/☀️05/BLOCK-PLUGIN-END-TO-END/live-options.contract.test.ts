import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { argControl } from "@semio-tech/framework-manifest/action-types-and-semantics";
import { effectiveActionArgs } from "@semio-tech/framework-action-argument-resolution";
import Ajv2020 from "ajv/dist/2020.js";

const data = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const schema = data("./live-options.schema.json");
const fixture = data("./live-options.cases.json");
const ajv = new Ajv2020({ allErrors: true, strict: true });

for (const row of fixture.schemaCases) test(row.name, () => {
  const valid = ajv.compile(schema.$defs[row.type]);
  expect(valid(row.value)).toBe(row.valid);
});

test("the proposed page acceptance rules reject stale and invalid continuations", () => {
  for (const row of fixture.pageCases) {
    const { state, page } = row;
    const accepted = !state.cancelled && page.generation === state.generation && page.revision === state.revision && page.cursor === state.cursor && (page.next === null || page.next !== page.cursor) && !page.items.some((item: any) => state.ids.includes(item.id));
    expect(accepted, row.name).toBe(row.accepted);
  }
});

test("the proposed submit carries the chosen value and untouched coordinates", () => {
  for (const row of fixture.submissions) {
    const accepted = row.available.includes(row.args.kind) && row.revision === row.currentRevision && !row.cancelled;
    expect(accepted, row.name).toBe(row.accepted);
    if (accepted) expect({ ...row.args }).toEqual(row.expectedArgs);
  }
});

test("the proposed source overlays authored rows and retains stable catalog order", () => {
  const { shipped, authored, expected } = fixture.projection;
  const rows = [...shipped];
  for (const row of authored) {
    const index = rows.findIndex((entry: any) => entry.id === row.id);
    if (index < 0) rows.push(row); else rows[index] = row;
  }
  expect(rows).toEqual(expected);
});

test("the actual descriptor leaves snapshot choices empty and retains other staged arguments", () => {
  const label = { native: { en: "Kind", de: "Art" }, reuse: { en: "Kind", de: "Art" } };
  const def = { id: "kind", label, required: true, schema: { kind: "string" as const, options: [], optionSource: { kind: "snapshot" as const, pointer: "/catalog" } } };
  expect(argControl(def)).toEqual({ kind: "select", options: [] });
  expect(effectiveActionArgs([def], { kind: "imported-wall" }, { x: 12, y: -4 })).toEqual({ kind: "imported-wall", x: 12, y: -4 });
});
