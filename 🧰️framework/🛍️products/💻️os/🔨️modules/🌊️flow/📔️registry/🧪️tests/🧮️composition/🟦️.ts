/** 🧮️ Second implementation of the extension composition rules of `📔️registry/🧮️composition/🦀️.rs`, decided over the same
 * fixture, with Ajv checking every admitted manifest against the published manifest schema. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import schema from "../../../🧩️extensions/🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️composition.json";
import lifecycle from "../🧫️fixtures/🔣️lifecycle.json";

type Channel = { name: string; valueTypes?: string[] };
type Operator = { id: string; inputs: Channel[]; outputs: Channel[] };
type Control = { operator: string; channel: string; kind: string; min?: number; max?: number; step?: number; choices?: string[] };
type Display = { kind: string; operator?: string; channel?: string; valueType?: string };
type Contributes = {
  schemas?: { id: string }[];
  operators?: Operator[];
  conversions?: { from: string; to: string; operator: string }[];
  controls?: Control[];
  displays?: Display[];
  templates?: { id: string; tree: { neurons: unknown[] } }[];
};
type Manifest = { id: string; version: string; contributes?: Contributes };
type Contribution = { pluginId: string; manifest: unknown };
type Diagnostic = { extensionId: string; pluginId: string; code: string; member: string; subject?: string; other?: string };

const admits = new Ajv({ strict: false }).compile(schema);

type WiredTree = { readonly neurons: readonly { readonly id: string; readonly tree?: WiredTree }[]; readonly synapses?: readonly { readonly id: string; readonly from: string; readonly to: string }[] };

function danglingWire(tree: WiredTree): string | undefined {
  const held = new Set(tree.neurons.map((neuron) => neuron.id));
  const own = (tree.synapses ?? []).find((wire) => !held.has(wire.from) || !held.has(wire.to))?.id;
  return own ?? tree.neurons.map((neuron) => (neuron.tree ? danglingWire(neuron.tree) : undefined)).find((wire) => wire !== undefined);
}

function compose(contributions: readonly Contribution[]) {
  const table = new Map<string, { pluginId: string; manifest: Manifest }>();
  const diagnostics: Diagnostic[] = [];
  for (const row of [...contributions].sort((a, b) => a.pluginId.localeCompare(b.pluginId))) {
    const manifest = row.manifest as Manifest;
    const held = table.get(manifest.id);
    if (held) diagnostics.push({ extensionId: manifest.id, pluginId: row.pluginId, code: "duplicateExtension", member: "id", subject: manifest.id, other: held.pluginId });
    else table.set(manifest.id, { pluginId: row.pluginId, manifest });
  }
  const loaded: string[] = [];
  const operators = new Map<string, string>();
  const schemas = new Map<string, { owner: string; text: string }>();
  const conversions = new Map<string, { owner: string; operator: string }>();
  const templates = new Map<string, string>();
  const controls: string[] = [];
  const displays: string[] = [];
  for (const [id, { pluginId, manifest }] of [...table].sort(([a], [b]) => a.localeCompare(b))) {
    const refuse = (code: string, member: string, subject?: string, other?: string) => diagnostics.push({ extensionId: id, pluginId, code, member, subject, other });
    if (!admits(manifest)) {
      refuse("unreadable", "manifest");
      continue;
    }
    if (!/^\d+(\.\d+){0,2}(-[0-9A-Za-z.-]+)?$/u.test(manifest.version)) {
      refuse("invalidVersion", "version", manifest.version);
      continue;
    }
    loaded.push(id);
    const contributes = manifest.contributes!;
    const own = new Map<string, Operator>();
    for (const entry of contributes.schemas ?? []) {
      const held = schemas.get(entry.id);
      if (!held) schemas.set(entry.id, { owner: id, text: JSON.stringify(entry) });
      else if (held.text !== JSON.stringify(entry)) refuse("duplicateSchema", "schemas", entry.id, held.owner);
    }
    for (const operator of contributes.operators ?? []) {
      const owner = fixture.builtIn.includes(operator.id) ? "flow" : operators.get(operator.id);
      if (owner) refuse("duplicateOperator", "operators", operator.id, owner);
      else {
        operators.set(operator.id, id);
        own.set(operator.id, operator);
      }
    }
    for (const { from, to, operator } of contributes.conversions ?? []) {
      const held = conversions.get(`${from}>${to}`);
      const converter = own.get(operator);
      const carries = (channel: Channel | undefined, type: string) => channel !== undefined && (!channel.valueTypes?.length || channel.valueTypes.includes(type));
      if (!converter) refuse("unknownOperator", "conversions", operator);
      else if (!carries(converter.inputs[0], from) || !carries(converter.outputs[0], to)) refuse("invalidConversion", "conversions", `${from} → ${to}`, operator);
      else if (held) refuse("duplicateConversion", "conversions", `${from} → ${to}`, held.owner);
      else conversions.set(`${from}>${to}`, { owner: id, operator });
    }
    for (const control of contributes.controls ?? []) {
      const operator = own.get(control.operator);
      const subject = `${control.operator}.${control.channel}`;
      const bounded = control.min === undefined || control.max === undefined || control.min < control.max;
      const complete = control.kind === "slider" ? control.min !== undefined && control.max !== undefined : control.kind === "choice" ? (control.choices?.length ?? 0) > 0 : true;
      if (!operator) refuse("unknownOperator", "controls", control.operator);
      else if (!operator.inputs.some((channel) => channel.name === control.channel)) refuse("unknownChannel", "controls", subject);
      else if (!bounded || !complete || (control.step ?? 1) <= 0) refuse("invalidControl", "controls", subject);
      else controls.push(subject);
    }
    for (const display of contributes.displays ?? []) {
      if (display.operator !== undefined && display.channel !== undefined && display.valueType === undefined) {
        const operator = own.get(display.operator);
        if (!operator) refuse("unknownOperator", "displays", display.operator);
        else if (!operator.outputs.some((channel) => channel.name === display.channel)) refuse("unknownChannel", "displays", `${display.operator}.${display.channel}`);
        else displays.push(`${display.operator}.${display.channel}`);
      } else if (display.operator === undefined && display.channel === undefined && display.valueType) displays.push(display.valueType);
      else refuse("invalidDisplay", "displays", display.kind[0]!.toUpperCase() + display.kind.slice(1));
    }
    for (const template of contributes.templates ?? []) {
      const owner = templates.get(template.id);
      const wire = danglingWire(template.tree);
      if (!template.id || template.tree.neurons.length === 0) refuse("invalidTemplate", "templates", template.id);
      else if (wire !== undefined) refuse("danglingWire", "templates", template.id, wire);
      else if (owner) refuse("duplicateTemplate", "templates", template.id, owner);
      else templates.set(template.id, id);
    }
  }
  return { loaded, operators, conversions, controls, displays, templates: [...templates.keys()], diagnostics, table };
}

const row = (entry: Diagnostic) => [entry.extensionId, entry.pluginId, entry.code, entry.member, entry.code === "unreadable" ? "" : (entry.subject ?? ""), entry.other ?? ""].join("|");

test("every composition case is decided as the fixture says", () => {
  for (const scenario of fixture.cases) {
    const result = compose(scenario.contributions);
    const expected = scenario.expected;
    expect(result.loaded).toEqual(expected.loaded);
    expect(Object.fromEntries(result.operators)).toEqual(expected.operators as Record<string, string>);
    expect(Object.fromEntries([...result.conversions].map(([pair, held]) => [pair, held.operator]))).toEqual(expected.conversions as Record<string, string>);
    expect([...result.controls].sort()).toEqual([...expected.controls].sort());
    expect([...result.displays].sort()).toEqual([...expected.displays].sort());
    expect([...result.templates].sort()).toEqual([...expected.templates].sort());
    expect(result.diagnostics.map(row).sort()).toEqual((expected.diagnostics as Diagnostic[]).map(row).sort());
  }
});

test("each step names exactly the operators of the extensions that changed", () => {
  let before = compose([]);
  for (const step of fixture.steps) {
    const after = compose(step.contributions);
    const changed = (id: string) => JSON.stringify(before.table.get(id)) !== JSON.stringify(after.table.get(id));
    const named = [...before.operators, ...after.operators].filter(([, extension]) => changed(extension)).map(([operator]) => operator);
    expect([...new Set(named)].sort()).toEqual(step.changed);
    before = after;
  }
});

test("a node keeps every wire while its extension is missing", () => {
  const { node, cases } = fixture.missing;
  const contribution = fixture.cases[0]!.contributions[1]!;
  for (const scenario of cases) {
    const operator = scenario.loaded ? (contribution.manifest as unknown as Manifest).contributes!.operators!.find((entry) => entry.id === node.neuronKind) : undefined;
    const ports = (declared: Channel[], wired: string[]) => [...declared.map((channel) => [channel.name, true]), ...wired.filter((name) => !declared.some((channel) => channel.name === name)).map((name) => [name, false])];
    const wires = node.wires as { into?: string; outOf?: string }[];
    expect(ports(operator?.inputs ?? [], wires.flatMap((wire) => (wire.into ? [wire.into] : [])))).toEqual(scenario.inputs);
    expect(ports(operator?.outputs ?? [], wires.flatMap((wire) => (wire.outOf ? [wire.outOf] : [])))).toEqual(scenario.outputs);
  }
});

test("install, use, disable, update and remove compose as the lifecycle fixture says", () => {
  const manifests = lifecycle.manifests as unknown as Record<string, unknown>;
  let before = compose([]);
  for (const step of lifecycle.steps) {
    const disabled = step.disabled as readonly string[];
    const after = compose((step.installed as { pluginId: string; manifest: string }[]).filter((row) => !disabled.includes(row.pluginId)).map((row) => ({ pluginId: row.pluginId, manifest: manifests[row.manifest] })));
    const expected = step.expected;
    expect(after.loaded, step.id).toEqual(expected.loaded);
    expect([...after.operators.keys()].sort(), step.id).toEqual([...expected.operators].sort());
    expect(after.conversions.get(`number>${lifecycle.amount}`)?.operator ?? null, step.id).toEqual(expected.conversion);
    expect(after.diagnostics.map(row).sort(), step.id).toEqual((expected.diagnostics as Diagnostic[]).map(row).sort());
    const changed = (id: string) => JSON.stringify(before.table.get(id)) !== JSON.stringify(after.table.get(id));
    expect([...new Set([...before.operators, ...after.operators].filter(([, extension]) => changed(extension)).map(([operator]) => operator))].sort(), step.id).toEqual([...expected.changed].sort());
    before = after;
  }
});
