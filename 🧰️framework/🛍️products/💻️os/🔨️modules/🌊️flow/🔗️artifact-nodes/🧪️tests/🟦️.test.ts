/** 🔮️ Independent interpreter of the artifact node rules: it shares only the JSON cases with the Rust crate and hashes with node's own SHA-256. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { Document, NodeIO } from "@gltf-transform/core";
import Ajv2020 from "ajv/dist/2020";
import { PNG } from "pngjs";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import cases from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import catalogue from "../🚪️outputs/🔣️.json" with { type: "json" };

type Value = null | boolean | number | string | Value[] | { [key: string]: Value };
type Event = { event: string; node: string; item: number[]; mutationId?: string; inputHash?: string; op?: string; artifactId?: string; revision?: string; duplicate?: boolean; code?: string };
type Slot = { sequence: number; generation: number; artifactId?: string; owned?: boolean; appliedHash?: string | null; appliedId?: string; lastId?: string; pending?: { mutationId: string; inputHash: string; creating: boolean }; failed?: { mutationId: string; inputHash: string; code: string } };

const bytes = (text: string) => Buffer.from(text, "utf8");
function canonical(value: Value): string {
  if (typeof value === "number") {
    if (Number.isInteger(value) && Math.abs(value) <= Number.MAX_SAFE_INTEGER) return String(value);
    const buffer = Buffer.alloc(8);
    buffer.writeDoubleBE(value);
    return `~${buffer.toString("hex")}`;
  }
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value !== null && typeof value === "object") return `{${Object.keys(value).sort((a, b) => Buffer.compare(bytes(a), bytes(b))).map(key => `${JSON.stringify(key)}:${canonical(value[key]!)}`).join(",")}}`;
  return JSON.stringify(value);
}
const hash = (value: Value) => createHash("sha256").update(canonical(value)).digest("hex").slice(0, 32);
const keyOf = (node: string, item: number[]) => canonical([node, item]);

function fold(events: Event[]): Map<string, { node: string; item: number[]; slot: Slot }> {
  const slots = new Map<string, { node: string; item: number[]; slot: Slot }>();
  for (const event of events) {
    const key = keyOf(event.node, event.item);
    const entry = slots.get(key) ?? { node: event.node, item: event.item, slot: { sequence: 0, generation: 0 } };
    slots.set(key, entry);
    const slot = entry.slot;
    if (event.event === "sent" && slot.appliedId !== event.mutationId) {
      if (slot.lastId !== event.mutationId) slot.sequence += 1;
      slot.lastId = event.mutationId;
      slot.pending = { mutationId: event.mutationId!, inputHash: event.inputHash!, creating: event.op === "create" && slot.artifactId === undefined };
      delete slot.failed;
    } else if (event.event === "applied") {
      if (slot.pending?.mutationId === event.mutationId) {
        const creating = slot.pending!.creating;
        slot.appliedHash = creating && event.duplicate ? null : slot.pending!.inputHash;
        slot.appliedId = event.mutationId;
        slot.artifactId = event.artifactId;
        slot.owned ||= creating;
        delete slot.pending;
        delete slot.failed;
      } else slot.artifactId ??= event.artifactId;
    } else if (event.event === "failed" && slot.pending?.mutationId === event.mutationId) {
      slot.failed = { mutationId: event.mutationId!, inputHash: slot.pending!.inputHash, code: event.code! };
      delete slot.pending;
    } else if (event.event === "released") entry.slot = { sequence: slot.sequence, generation: slot.generation + 1 };
  }
  return slots;
}

function reconcile(documentId: string, log: Event[], intents: any[], context: any) {
  const slots = fold(log);
  const outcome = { sends: [] as any[], events: [] as Event[], holds: [] as any[], errors: [] as any[], orphans: [] as any[] };
  const run = new Set<string>(context.run ?? []);
  const inFlight = new Set<string>(context.inFlight ?? []);
  const order = (a: { node: string; item: number[] }, b: { node: string; item: number[] }) => Buffer.compare(bytes(a.node), bytes(b.node)) || a.item.map((n, i) => n - (b.item[i] ?? -1)).find(d => d !== 0) || a.item.length - b.item.length;
  for (const intent of [...intents].sort(order)) {
    const { node, item } = intent;
    const at = { node, item };
    if (intent.op === "update" ? intent.target === undefined || intent.mutation === undefined : intent.kind === undefined) { outcome.errors.push({ ...at, code: "invalid" }); continue; }
    const slot: Slot = slots.get(keyOf(node, item))?.slot ?? { sequence: 0, generation: 0 };
    const desired = hash({ op: intent.op, kind: intent.kind ?? null, name: intent.name ?? null, mutation: intent.mutation ?? null, target: intent.target?.artifactId ?? null, inputs: intent.inputs });
    const manual = intent.apply === "manual" && !run.has(node);
    const creating = intent.op === "create" && slot.artifactId === undefined;
    const refusal = (id: string) => (run.has(node) ? undefined : context.refused?.[id]);
    const send = (mutationId: string, record: boolean) => {
      const op = creating ? "create" : "update";
      const artifactId = intent.op === "update" ? intent.target.artifactId : slot.artifactId;
      outcome.sends.push({ ...at, op, mutationId, inputs: intent.inputs, ...(intent.kind === undefined ? {} : { kind: intent.kind }), ...(intent.name === undefined ? {} : { name: intent.name }), ...(intent.op === "update" ? { kind: intent.kind ?? intent.target.kind, spaceId: intent.target.spaceId } : {}), ...(creating ? {} : { artifactId }), ...(intent.mutation === undefined ? {} : { mutation: intent.mutation }) });
      if (record) outcome.events.push({ event: "sent", ...at, mutationId, inputHash: desired, op });
    };
    const pending = slot.pending;
    if (pending !== undefined) {
      if (inFlight.has(pending.mutationId)) { outcome.holds.push({ ...at, reason: "in-flight" }); continue; }
      const same = pending.inputHash === desired;
      if (same || creating) {
        const refused = refusal(pending.mutationId);
        if (refused !== undefined) outcome.errors.push({ ...at, code: refused });
        else if (!same && manual) outcome.holds.push({ ...at, reason: "manual" });
        else send(pending.mutationId, !same);
        continue;
      }
    }
    const failed = slot.failed?.inputHash === desired ? slot.failed : undefined;
    if (failed !== undefined && !run.has(node)) { outcome.errors.push({ ...at, code: failed.code }); continue; }
    if (pending === undefined && failed === undefined && slot.appliedHash === desired) continue;
    if (manual) { outcome.holds.push({ ...at, reason: "manual" }); continue; }
    send(failed?.mutationId ?? (creating ? hash([documentId, node, item, "create", intent.kind, slot.generation]) : hash([documentId, node, item, intent.op === "update" ? intent.target.artifactId : slot.artifactId!, desired, slot.sequence])), true);
  }
  const wanted = new Set(intents.map(intent => keyOf(intent.node, intent.item)));
  const suspended = new Set<string>(context.suspended ?? []);
  for (const [key, { node, item, slot }] of [...slots].sort((a, b) => order(a[1], b[1]))) {
    if (slot.owned && !wanted.has(key) && !suspended.has(node)) outcome.orphans.push({ node, item, artifactId: slot.artifactId });
  }
  return outcome;
}

function settle(sends: any[], answers: any[]) {
  const settlement = { events: [] as Event[], refused: {} as Record<string, string> };
  for (const answer of answers) {
    const sent = sends.find(send => send.mutationId === answer.mutationId);
    if (sent === undefined) continue;
    const { node, item, mutationId } = sent;
    if (answer.code === undefined) settlement.events.push({ event: "applied", node, item, mutationId, artifactId: answer.artifactId, revision: answer.revision, duplicate: answer.duplicate });
    else if (answer.code === "missing-right") settlement.refused[mutationId] = "missing-right";
    else if (answer.code === "unavailable" || answer.code === "capability") settlement.refused[mutationId] = "unavailable";
    else settlement.events.push({ event: "failed", node, item, mutationId, code: ["conflict", "target-deleted"].includes(answer.code) ? answer.code : "invalid" });
  }
  return settlement;
}

function refuseCycles(wires: string[][], reads: any[], writes: any[], own = ""): string[] {
  const edges = [...wires, ...writes.flatMap(write => reads.filter(read => read.artifactId === write.artifactId).map(read => [write.node, read.node]))];
  const reaches = (from: string, goal: string) => {
    const seen = new Set<string>();
    const queue = [from];
    while (queue.length > 0) {
      const at = queue.pop()!;
      for (const [source, target] of edges) {
        if (source !== at) continue;
        if (target === goal) return true;
        if (!seen.has(target!)) { seen.add(target!); queue.push(target!); }
      }
    }
    return false;
  };
  return [...new Set(writes.filter(write => write.artifactId === own || reaches(write.node, write.node)).map(write => write.node as string))].sort();
}

const fixed = (id: string, direction: string, type: string, required: boolean, en: string, de: string) => ({ id, direction, type, required, label: { en, de } });
function ports(node: string, descriptor: any, mutation: string | undefined, opened: string[] = []) {
  const reference = fixed("artifact", "out", "artifact", false, "Artifact", "Artefakt");
  const revision = fixed("revision", "out", "text", false, "Revision", "Revision");
  const written = [reference, revision, fixed("applied", "out", "boolean", false, "Applied", "Angewendet")];
  const inputs = (fields: any[] = []) => fields.map(field => ({ id: field.id, direction: "in", type: field.type, required: field.required === true, label: field.label }));
  if (node === "artifact.read") return [fixed("@artifact", "in", "artifact", true, "Artifact", "Artefakt"), reference, fixed("content", "out", "dictionary", false, "Content", "Inhalt"), revision,
    ...opened.flatMap(id => (descriptor?.fields ?? []).filter((field: any) => field.id === id).map((field: any) => ({ id: `field:${id}`, direction: "out", type: field.type, required: false, label: field.label })))];
  if (node === "artifact.create") return [fixed("@kind", "in", "text", true, "Kind", "Art"), fixed("@name", "in", "text", true, "Name", "Name"),
    ...(descriptor?.mutations.length ? [fixed("@mutation", "in", "text", false, "Initial change", "Erste Änderung")] : []), ...inputs(descriptor?.initial), ...inputs(descriptor?.mutations.find((entry: any) => entry.id === mutation)?.args), ...written];
  return [fixed("@artifact", "in", "artifact", true, "Artifact", "Artefakt"), fixed("@mutation", "in", "text", true, "Mutation", "Mutation"), ...inputs(descriptor?.mutations.find((entry: any) => entry.id === mutation)?.args), ...written];
}

const sorted = (value: Record<string, Value>) => Object.keys(value).sort((a, b) => Buffer.compare(bytes(a), bytes(b)));
const json = (value: Value): string => Array.isArray(value) ? `[${value.map(json).join(",")}]` : value !== null && typeof value === "object" ? `{${sorted(value).map(key => `${JSON.stringify(key)}:${json(value[key]!)}`).join(",")}}` : JSON.stringify(value);
const cell = (value: Value | undefined) => {
  const text = value === undefined || value === null ? "" : typeof value === "string" ? value : json(value);
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
};
const plain = (value: any): any => {
  if (Array.isArray(value)) return value.map(plain);
  if (value === null || typeof value !== "object") return value;
  if (["number", "text", "boolean"].includes(value.$schema)) return plain(value.value ?? null);
  if (value.$schema === "list") return Object.keys(value).filter(key => key !== "$schema").sort((a, b) => Number(a) - Number(b)).map(key => plain(value[key]));
  return Object.fromEntries(Object.entries(value).filter(([key]) => !(key === "$schema" && value.$schema === "dictionary")).map(([key, item]) => [key, plain(item)]));
};
const table = (value: Value) => {
  const rows = Array.isArray(value) ? value : [value];
  const records = rows.length > 0 && rows.every(row => row !== null && typeof row === "object" && !Array.isArray(row)) ? (rows as Record<string, Value>[]) : undefined;
  const header = records && [...new Set(records.flatMap(sorted))].sort((a, b) => Buffer.compare(bytes(a), bytes(b)));
  const cells: Value[][] = records ? [header!, ...records.map(record => header!.map(key => record[key] ?? null))] : rows.map(row => (Array.isArray(row) ? row : [row]));
  return cells.map(row => `${row.map(cell).join(",")}\r\n`).join("");
};
const signed = (text: unknown, signature: string) => typeof text === "string" && /^[A-Za-z0-9+/]+={0,2}$/.test(text) && Buffer.from(text, "base64").subarray(0, signature.length).toString("latin1") === signature;
const meshOf = (value: any) => (value?.$schema === "mesh" ? (JSON.parse(value.data) as { vertices: number[][]; faces: number[][] }) : undefined);
const fan = (faces: number[][]) => faces.flatMap(face => face.slice(2).map((corner, index) => [face[0]!, face[index + 1]!, corner]));
function glb(mesh: { vertices: number[][]; faces: number[][] }) {
  const document = new Document();
  const buffer = document.createBuffer();
  const positions = document.createAccessor().setType("VEC3").setArray(new Float32Array(mesh.vertices.flat())).setBuffer(buffer);
  const indices = document.createAccessor().setType("SCALAR").setArray(new Uint32Array(fan(mesh.faces).flat())).setBuffer(buffer);
  const primitive = document.createPrimitive().setAttribute("POSITION", positions).setIndices(indices);
  document.createScene().addChild(document.createNode().setMesh(document.createMesh().addPrimitive(primitive)));
  return new NodeIO().writeBinary(document);
}
function exportData(format: string, value: any): string | undefined {
  if (format === "json") return json(value);
  if (format === "txt") return typeof value === "string" ? value : json(value);
  if (format === "csv") return table(value);
  if (format === "svg") return typeof value === "string" && /^\s*(<\?xml[\s\S]*)?<svg/.test(value) ? value : undefined;
  if (format === "png") {
    const url = typeof value === "string" ? value : value?.dataUrl;
    const data = typeof url === "string" && url.startsWith("data:image/png;base64,") ? url.slice("data:image/png;base64,".length) : undefined;
    return signed(data, "\x89PNG\r\n\x1a\n") ? data : undefined;
  }
  const mesh = meshOf(value);
  if (format === "obj") {
    if (typeof value === "string") return /^v /m.test(value) ? value : undefined;
    return mesh && `o mesh\n${mesh.vertices.map(vertex => `v ${vertex.join(" ")}\n`).join("")}${fan(mesh.faces).map(face => `f ${face.map(corner => corner + 1).join(" ")}\n`).join("")}`;
  }
  if (typeof value === "string") return signed(value, "glTF") ? value : undefined;
  return mesh && "";
}
function exportFile({ format, name, value }: { format: string; name: string; value: Value }) {
  const known = catalogue.formats.find(entry => entry.id === format);
  if (!known) return { error: "unsupported-format" };
  const data = exportData(format, plain(value));
  if (data === undefined) return { error: "unfit-value" };
  return { file: { filename: `${(name || "export").replace(/[\/\\:*?"<>|\u0000-\u001f]/g, "_")}.${format}`, mimeType: known.mimeType, data, ...(format === "png" || format === "glb" ? { encoding: "base64" } : {}) } };
}
const readArgument = (type: string, value: any): any => {
  const bare = plain(value);
  const text = (entry: any) => (typeof entry === "string" ? entry : typeof entry === "number" || typeof entry === "boolean" ? String(entry) : undefined);
  if (type === "text") return text(bare) || null;
  if (type === "number") {
    const number = typeof bare === "number" ? bare : typeof bare === "string" && bare.trim() !== "" ? Number(bare.trim()) : Number.NaN;
    return Number.isFinite(number) ? number : null;
  }
  if (type === "boolean") return typeof bare === "boolean" ? bare : bare === "true" ? true : bare === "false" ? false : null;
  const items = Array.isArray(bare) ? bare.map(text).filter(item => item !== undefined) : (text(bare) ?? "").split(",").map(item => item.trim()).filter(Boolean);
  return items.length ? items : null;
};
function actionRequest({ action, value }: { action: string; value?: Value }) {
  if (action === "") return { error: "no-action" };
  const known = catalogue.actions.find(entry => entry.id === action);
  if (!known) return { error: "unknown-action" };
  const wired = value === undefined ? undefined : plain(value);
  const named = wired !== null && typeof wired === "object" && !Array.isArray(wired) && known.args.some(arg => arg.name in wired) ? wired : undefined;
  const required = known.args.filter(arg => arg.required);
  const single = known.args.length === 1 ? known.args[0]!.name : required.length === 1 ? required[0]!.name : undefined;
  const args: Record<string, unknown> = {};
  for (const arg of known.args) {
    const given = named ? named[arg.name] : single === arg.name ? wired : undefined;
    const read = given === undefined ? null : readArgument(arg.type, given);
    if (read !== null) args[arg.name] = read;
    else if (arg.required) return { error: "missing-argument" };
  }
  return { request: { action, args } };
}

test("canonical text and mutation ids are pinned", () => {
  const { value, canonical: text, mutationId, numbers } = cases.derivation;
  expect(canonical(value as Value)).toBe(text);
  expect(hash(value as Value)).toBe(mutationId);
  expect(canonical(numbers.value)).toBe(numbers.canonical);
});

for (const scenario of cases.reconcile) test(scenario.name, () => {
  const log: Event[] = [];
  const known = new Map<string, { id: string; inputHash: string }>();
  const symbolOf = (id: string) => [...known].find(entry => entry[1].id === id)?.[0];
  const resolve = (symbol: string) => known.get(symbol.replace("$", ""))!.id;
  for (const step of scenario.steps as any[]) {
    for (const event of step.apply) log.push({ ...event, ...(event.mutationId ? { mutationId: resolve(event.mutationId) } : {}), ...(event.inputHash ? { inputHash: known.get(event.inputHash.slice(1))!.inputHash } : {}) });
    const context = { ...step.context, inFlight: step.context?.inFlight?.map(resolve), refused: Object.fromEntries(Object.entries(step.context?.refused ?? {}).map(([symbol, code]) => [resolve(symbol), code])) };
    const outcome = reconcile(scenario.documentId, JSON.parse(JSON.stringify(log)), step.intents, context);
    step.expect.sends.forEach((expected: any, index: number) => {
      const sent = outcome.sends[index];
      if (sent === undefined || known.has(expected.mutationId)) return;
      expect(symbolOf(sent.mutationId)).toBeUndefined();
      known.set(expected.mutationId, { id: sent.mutationId, inputHash: outcome.events.find(event => event.mutationId === sent.mutationId)!.inputHash! });
    });
    const named = (entry: { mutationId?: string }) => ({ ...entry, mutationId: symbolOf(entry.mutationId!) });
    expect({ ...outcome, sends: outcome.sends.map(named), events: outcome.events.map(({ node, item, mutationId }) => ({ node, item, mutationId: symbolOf(mutationId!) })) }).toEqual(step.expect);
    log.push(...outcome.events);
  }
});

for (const scenario of cases.settle as any[]) test(scenario.name, () => expect(settle(scenario.sends, scenario.answers)).toEqual(scenario.settlement));
for (const scenario of cases.cycles) test(scenario.name, () => expect(refuseCycles(scenario.wires, scenario.reads, scenario.writes, scenario.document)).toEqual(scenario.refused));
for (const scenario of cases.ports as any[]) test(scenario.name, () => expect(ports(scenario.node, scenario.descriptor, scenario.mutation, scenario.opened)).toEqual(scenario.ports));
const positions = (vertices: ArrayLike<number>, corners: ArrayLike<number>) => Array.from({ length: corners.length / 3 }, (_, face) => [0, 1, 2].map(at => [0, 1, 2].map(axis => vertices[corners[face * 3 + at]! * 3 + axis]!)));
for (const scenario of cases.outputs as any[]) test(scenario.name, async () => {
  const result: any = scenario.export ? exportFile(scenario.export) : actionRequest(scenario.action);
  if (scenario.error) return expect(result).toEqual({ error: scenario.error });
  if (!scenario.export) return expect(result).toEqual({ request: scenario.request });
  if (scenario.binary) {
    const { data, ...head } = result.file;
    expect(head).toEqual(scenario.binary);
    const bytes = await glb(meshOf(scenario.export.value)!);
    const primitive = (await new NodeIO().readBinary(bytes)).getRoot().listMeshes()[0]!.listPrimitives()[0]!;
    expect(positions(primitive.getAttribute("POSITION")!.getArray()!, primitive.getIndices()!.getArray()!)).toEqual(scenario.triangles);
    return;
  }
  expect(result).toEqual({ file: scenario.file });
  if (scenario.pixels) expect([...PNG.sync.read(Buffer.from(scenario.file.data, "base64")).data]).toEqual(scenario.pixels);
  if (scenario.triangles) {
    const geometry = (new OBJLoader().parse(scenario.file.data).children[0] as any).geometry;
    const corners = geometry.getAttribute("position").array as Float32Array;
    expect(positions(corners, Array.from({ length: corners.length / 3 }, (_, index) => index))).toEqual(scenario.triangles);
  }
});
for (const scenario of cases.arguments as any[]) test(`a ${scenario.type} argument reads ${JSON.stringify(scenario.value)}`, () => expect(readArgument(scenario.type, scenario.value)).toEqual(scenario.result));
test("every format, action, argument and refusal has a text in every language", () => {
  const labels = [...catalogue.formats.flatMap(entry => [entry.label, entry.summary, entry.needs]), ...catalogue.actions.flatMap(entry => [entry.label, ...entry.args.map(arg => arg.label)]), ...catalogue.refusals.map(entry => entry.label)];
  for (const label of labels) expect([Object.keys(label).sort(), label.en.length > 0 && label.de.length > 0]).toEqual([["de", "en"], true]);
});

test("every case conforms to the schema", () => {
  const ajv = new Ajv2020({ strict: false }).addSchema(schema);
  const check = (name: string, value: unknown) => {
    const validate = ajv.getSchema(`${schema.$id}#/$defs/${name}`)!;
    expect({ name, value, errors: validate(value) ? null : validate.errors }).toEqual({ name, value, errors: null });
  };
  for (const scenario of cases.reconcile as any[]) for (const step of scenario.steps) {
    for (const intent of step.intents) check("intent", intent);
    for (const event of step.apply) check("event", event);
    for (const send of step.expect.sends) check("send", send);
    if (step.context) check("context", step.context);
  }
  for (const scenario of cases.ports as any[]) {
    if (scenario.descriptor) check("descriptor", scenario.descriptor);
    for (const port of scenario.ports) check("port", port);
  }
  for (const scenario of cases.settle as any[]) for (const answer of scenario.answers) check("answer", answer);
});

const bare = (value: any) => value !== null && typeof value === "object" && ["number", "text", "boolean"].includes(value.$schema) ? value.value ?? null : value;
function operate(operator: string, input: Record<string, any>): { output?: Record<string, any>; error?: string } {
  const text = (key: string) => typeof input[key] === "string" && input[key] !== "" ? input[key] as string : undefined;
  const target = input["@artifact"]?.$schema === "artifact" && input["@artifact"].artifactId !== undefined ? input["@artifact"] : undefined;
  if (operator === "artifact.read") {
    if (!target) return { error: "Choose an artifact to read" };
    const fields = Object.fromEntries(Object.entries(input.content ?? {}).filter(([key]) => !key.startsWith("$")).map(([key, value]) => [`field:${key}`, value]));
    return { output: { artifact: target, ...(input.content === undefined ? {} : { content: input.content, ...fields }), ...(text("revision") ? { revision: input.revision } : {}) } };
  }
  const create = operator === "artifact.create";
  const missing = create ? (!text("@kind") ? "Choose the kind of artifact to create" : !text("@name") ? "Name the artifact to create" : undefined) : !target ? "Choose an artifact to update" : !text("@mutation") ? "Choose a change to apply" : undefined;
  if (missing) return { error: missing };
  const intent = {
    $schema: "artifactIntent", op: create ? "create" : "update", ...(create ? { kind: input["@kind"], name: input["@name"], ...(text("@mutation") ? { mutation: input["@mutation"] } : {}) } : { target, mutation: input["@mutation"] }), apply: text("@apply") === "live" ? "live" : "manual",
    inputs: Object.fromEntries(Object.entries(input).filter(([key]) => !key.startsWith("$") && !key.startsWith("@")).map(([key, value]) => [key, bare(value)])),
  };
  return { output: { intent, applied: text("@appliedRevision") !== undefined, ...(input["@appliedArtifact"] === undefined ? {} : { artifact: input["@appliedArtifact"] }), ...(text("@appliedRevision") ? { revision: input["@appliedRevision"] } : {}) } };
}

function intentItems(node: string, value: any, item: number[] = []): [string, number[]][] {
  if (value?.$schema === "artifactIntent") return [[node, item]];
  if (value?.$schema !== "list") return [];
  return Object.keys(value).filter(key => key !== "$schema").map(Number).sort((a, b) => a - b).flatMap(index => intentItems(node, value[index], [...item, index]));
}

function controlRows(node: string, kind: string, facts: any) {
  const { params, listing, kinds = [], owns, descriptor, writing, progress, opening } = facts;
  const row = (key: string, en: string, de: string, action: string, args: object, active = false) => ({ key, label: { en, de }, action, args, active });
  const choose = (key: string, en: string, de: string, field: string, value: unknown, active = false) => row(key, en, de, "flowArtifactChoose", { widgetId: node, field, value }, active);
  const patch = (field: string, value?: string) => ({ widgetIds: [node], field, ...(value === undefined ? {} : { value }) });
  const pick = (field: string, value: string, label: { en: string; de: string }, active: boolean) => row(`${field}:${value}`, label.en, label.de, "patchFlowWidgets", patch(field, value), active);
  const shown = (value: unknown) => (value === undefined ? "" : typeof value === "string" ? value : JSON.stringify(value));
  const entry = (key: string, en: string, de: string, field: string, value: unknown) => ({ ...row(key, en, de, "patchFlowWidgets", patch(field)), input: shown(value) });
  if (kind === "outputExport") return [...catalogue.formats.map(format => pick("format", format.id, format.label, format.id === params.format)), row("export", "Export", "Exportieren", "flowRunOutput", { widgetId: node })];
  if (kind === "outputAction") {
    const chosen = catalogue.actions.find(action => action.id === params.action);
    const inputs = (language: "en" | "de") => chosen!.args.map(arg => arg.label[language]).join(", ");
    const [en, de] = !chosen ? [`Unknown action “${params.action}” — choose one above`, `Unbekannte Aktion „${params.action}“ — oben eine wählen`] : chosen.args.length === 0 ? ["Run action", "Aktion ausführen"] : [`Run action (input: ${inputs("en")})`, `Aktion ausführen (Eingang: ${inputs("de")})`];
    return [...catalogue.actions.map(action => pick("action", action.id, action.label, action.id === params.action)), row("action", en!, de!, "flowRunOutput", { widgetId: node })];
  }
  const sources: Record<string, [string, string, string, string][]> = {
    inputSlider: [["field", "label", "Name", "Name"], ["live", "value", "Value", "Wert"], ["number", "min", "Minimum", "Minimum"], ["number", "max", "Maximum", "Maximum"], ["number", "step", "Step", "Schrittweite"]],
    inputNote: [["field", "text", "Note text", "Notiztext"]],
    inputImage: [["field", "src", "Image address", "Bildadresse"]],
    variable: [["field", "name", "Variable name", "Variablenname"], ["field", "schema", "Value type", "Werttyp"]],
  };
  if (!["artifact.read", "artifact.create", "artifact.update"].includes(kind)) return [
    ...(sources[kind] ?? []).map(([key, name, en, de]) => entry(`${key}:${name}`, en, de, name, params[name])),
    ...(kind === "inputImage" ? [row("image", "Choose image", "Bild wählen", "replaceImage", { id: node })] : []),
  ];
  const changed = descriptor?.mutations.find((mutation: { id: string }) => mutation.id === params["@mutation"]);
  const literals = kind === "artifact.read" ? [] : [...(kind === "artifact.create" ? (descriptor?.initial ?? []) : []), ...(changed?.args ?? [])].flatMap((arg: { id: string; type: string; label: { en: string; de: string } }) => {
    const field = `param:${arg.type}:${arg.id}`;
    if (arg.type === "boolean") return [{ ...pick(field, params[arg.id] === true ? "false" : "true", arg.label, params[arg.id] === true), key: `field:${arg.id}` }];
    if (arg.type !== "number" && arg.type !== "text") return [];
    return [entry(`${arg.type === "number" ? "number" : "field"}:${arg.id}`, arg.label.en, arg.label.de, field, params[arg.id])];
  });
  const picks = kind === "artifact.create"
    ? kinds.length === 0
      ? [choose("kinds:none", "No artifact kind can be created yet — load again", "Noch keine Artefaktart erstellbar — erneut laden", "list", "")]
      : (kinds as string[]).map(entry => choose(`kind:${entry}`, `New artifact of kind ${entry}`, `Neues Artefakt der Art ${entry}`, "kind", entry, entry === params["@kind"]))
    : listing.filter(entry => kind !== "artifact.update" || entry.writable !== false).map(entry => choose(`artifact:${entry.artifact.artifactId}`, `${entry.name} · ${entry.artifact.kind}`, `${entry.name} · ${entry.artifact.kind}`, "artifact", entry.artifact, entry.artifact.artifactId === params["@artifact"]?.artifactId));
  const live = params["@apply"] === "live";
  const name = kind === "artifact.create" ? [{ ...row("name", "Name", "Name", "flowArtifactChoose", { widgetId: node, field: "name" }), input: params["@name"] ?? "" }] : [];
  const mutations = kind === "artifact.read" ? [] : (descriptor?.mutations ?? []).map(({ id, label }: { id: string; label: { en: string; de: string } }) => choose(`mutation:${id}`, label.en, label.de, "mutation", id === params["@mutation"] && kind === "artifact.create" ? "" : id, id === params["@mutation"]));
  const count = progress ? ` ${progress[0]}/${progress[1]}` : "";
  return [
    choose("list", "Load artifacts", "Artefakte laden", "list", ""),
    ...picks,
    ...name,
    ...mutations,
    ...literals,
    ...(kind === "artifact.read" ? [] : [choose("live", "Apply live", "Sofort anwenden", "apply", live ? "manual" : "live", live), row("run", "Run", "Ausführen", "flowArtifactSync", { run: node })]),
    ...(writing ? [choose("cancel", `${opening ? "Opening to write" : "Writing"}${count} — cancel`, `${opening ? "Öffnet zum Schreiben" : "Schreibt"}${count} — abbrechen`, "cancel", "")] : []),
    ...(opening && !writing ? [choose("cancel-read", "Opening the artifact — cancel", "Artefakt wird geöffnet — abbrechen", "cancel-read", "")] : []),
    ...(owns ? [row("release", "Release created artifacts", "Erzeugte Artefakte freigeben", "flowArtifactRelease", { widgetId: node })] : []),
  ];
}

function watched(nodes: [string, string, any][], watching: Record<string, unknown>) {
  const wanted = Object.fromEntries(nodes.filter(([, operator, params]) => operator !== "artifact.create" && params["@artifact"]?.artifactId !== undefined).map(([node, , params]) => [node, params["@artifact"]]));
  return { wanted, start: Object.entries(wanted).filter(([node, artifact]) => canonical(artifact as Value) !== canonical((watching[node] ?? null) as Value)).sort(), stop: Object.keys(watching).filter(node => !(node in wanted)).sort() };
}

const typed = (name?: string) => ({ string: "text", number: "number", integer: "number", boolean: "boolean" } as Record<string, string>)[name ?? ""] ?? "dictionary";
const labelled = (label: any, fallback: string) => ({ en: label?.en ?? fallback, de: label?.de ?? label?.en ?? fallback });
const argument = (row: any) => ({ id: row.id, type: typed(row.schema?.kind), label: labelled(row.label, row.id), required: row.required === true });
function described(value: any) {
  return {
    kind: value.kind,
    fields: value.members.map((member: any) => ({ id: member.name, type: typed(member.type), label: labelled(undefined, member.name), required: false })),
    initial: value.initial.map(argument),
    mutations: value.mutations.map((mutation: any) => ({ id: mutation.id, label: labelled(mutation.label, mutation.id), args: mutation.args.map(argument) })),
  };
}

function descriptions(nodes: [string, string, any][]) {
  const wanted = (operator: string, params: any) => (operator === "artifact.create" ? (params["@kind"] ? { kind: params["@kind"] } : undefined) : operator.startsWith("artifact.") && params["@artifact"]?.artifactId !== undefined ? { artifact: params["@artifact"] } : undefined);
  return Object.fromEntries(nodes.flatMap(([node, operator, params]) => (wanted(operator, params) ? [[node, wanted(operator, params)]] : [])));
}

function shown(records: { item: number[]; slot: { artifactId?: string; revision?: string } }[], kind: string, spaceId: string) {
  const answered = (record?: (typeof records)[number]) => record?.slot.artifactId && record.slot.revision ? [{ $schema: "artifact", artifactId: record.slot.artifactId, kind, pin: "live", spaceId }, record.slot.revision] as const : undefined;
  const single = records.find(record => record.item.length === 0);
  if (single) return { artifacts: answered(single)?.[0] ?? null, revisions: answered(single)?.[1] ?? null };
  const list: (readonly [object, string])[] = [];
  for (let index = 0, next; (next = answered(records.find(record => record.item.length === 1 && record.item[0] === index))); index += 1) list.push(next);
  const listed = (values: unknown[]) => ({ $schema: "list", ...Object.fromEntries(values.map((value, index) => [String(index), value])) });
  return list.length === 0 ? { artifacts: null, revisions: null } : { artifacts: listed(list.map(entry => entry[0])), revisions: listed(list.map(entry => entry[1])) };
}

for (const scenario of cases.operators as any[]) test(scenario.name, () => expect(operate(scenario.operator, scenario.input)).toEqual(scenario.error ? { error: scenario.error } : { output: scenario.output }));
for (const scenario of cases.intents as any[]) test(scenario.name, () => expect(intentItems(scenario.node, scenario.outputs.intent)).toEqual(scenario.items));
for (const scenario of cases.controls as any[]) test(scenario.name, () => expect(controlRows(scenario.node, scenario.kind, scenario)).toEqual(scenario.rows));
for (const scenario of cases.watch as any[]) test(scenario.name, () => expect(watched(scenario.nodes, scenario.watching)).toEqual({ wanted: scenario.wanted, start: scenario.start, stop: scenario.stop }));
for (const scenario of cases.described as any[]) test(scenario.name, () => expect(described(scenario.value)).toEqual(scenario.descriptor));
for (const scenario of cases.descriptions as any[]) test(scenario.name, () => expect(descriptions(scenario.nodes)).toEqual(scenario.wanted));
for (const scenario of cases.stamped as any[]) test(scenario.name, () => {
  const declared = ports(scenario.operator, scenario.descriptor, scenario.mutation, scenario.descriptor.fields.map((field: { id: string }) => field.id)) as { id: string; direction: string }[];
  expect({ inputs: declared.filter(port => port.direction === "in").map(port => port.id), outputs: declared.filter(port => port.direction === "out").map(port => port.id) }).toEqual({ inputs: scenario.inputs, outputs: scenario.outputs });
});
for (const scenario of cases.results as any[]) test(scenario.name, () => expect(shown(scenario.records, "s.note", "s1")).toEqual({ artifacts: scenario.artifacts, revisions: scenario.revisions }));
