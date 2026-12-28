import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-text-source-patch.json";

const { inspectIfc4x3Source: inspectIfc4x3TextSource, planIfc4x3SourceHistory: planIfc4x3TextHistory,
  planIfc4x3Source: planIfc4x3TextSource, spliceIfc4x3SourceBlob: spliceIfc4x3TextBlob } = await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts")).href);
const id = BigInt(vector.product);

test("source edits preserve argument trivia, locate removed rows and refuse absent selections", async () => {
  const sample = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"), "utf8");
  const original = sample.replace("DATA;", "DATA;\r\n" + vector.comment).replace("'" + vector.old + "'", vector.slotBefore + "'" + vector.old + "'");
  const plan = await planIfc4x3TextSource([{ entities: { modified: [{ id, diff: { args: { modified: [{ index: vector.index, value: { kind: "string", value: vector.changed } }] } } }] } }]);
  expect(plan?.entities.size).toBe(1);
  const patches = await inspectIfc4x3TextSource(original, plan!, { batchSize: 1 });
  expect(patches?.length).toBe(1);
  const patch = patches![0]!;
  expect(original.slice(patch.start, patch.end)).toBe("'" + vector.old + "'");
  expect(patch.text).toBe(vector.serialized);
  expect(original.slice(0, patch.start) + patch.text + original.slice(patch.end)).toBe(
    original.replace(vector.slotBefore + "'" + vector.old + "'", vector.slotBefore + vector.serialized),
  );
  expect(await inspectIfc4x3TextSource(original, { entities: new Map([[987654n, new Map([[2, { kind: "string", value: "unknown" }]])]]) })).toBeUndefined();
  expect(await inspectIfc4x3TextSource(original, { entities: new Map([[id, new Map([[2, { kind: "unset" }]])]]) })).toBeDefined();
  expect(await inspectIfc4x3TextSource(original, { entities: new Map([[4n, new Map([[0, { kind: "string", value: "not a string slot" }]])]]) })).toBeUndefined();
  const removal = await planIfc4x3TextSource([{ entities: { removed: [{ id, index: 0 }] } }]);
  expect(removal?.removed?.has(id)).toBe(true);
  const removed = (await inspectIfc4x3TextSource(original, removal!))?.[0];
  expect(removed?.text).toBe("");
  expect(original.slice(removed?.start, removed?.end)).toMatch(/^#16\s*=\s*IFCWALL.*;$/su);
  const controller = new AbortController();
  const observed = new Error("cancel IFC text slot discovery");
  controller.abort(observed);
  await expect(inspectIfc4x3TextSource(original, plan!, { signal: controller.signal })).rejects.toThrow();
});

test("byte splicing preserves BOM, Unicode prefix and active history", async () => {
  const { parseIfc4x3Step } = await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts")).href);
  const { IfcEditHistory } = await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts")).href);
  const sample = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"), "utf8");
  const source = sample.replace("DATA;", "DATA;\r\n/* Bäume 🚧 ; #16 */").replace("'" + vector.old + "'", vector.slotBefore + "'" + vector.old + "'");
  const bom = new Uint8Array([239, 187, 191]);
  const original = new Blob([bom, source]);
  const history = await IfcEditHistory.create(await parseIfc4x3Step(source));
  const apply = (value: string) => history.executeAsync({ mutation: "setEntityValue", id, index: vector.index, path: [], value: { kind: "string", value } }, history.revision);
  await apply(vector.changed);
  await apply("Newer wall");
  await history.undoAsync(history.revision);
  const planned = await planIfc4x3TextHistory(history, {});
  const edits = await inspectIfc4x3TextSource(source, planned!);
  expect(edits?.[0]?.text).toBe(vector.serialized);
  const output = await spliceIfc4x3TextBlob(original, source, edits!, {});
  const expected = new Blob([bom, source.replace(vector.slotBefore + "'" + vector.old + "'", vector.slotBefore + vector.serialized)]);
  expect(new Uint8Array(await output!.arrayBuffer())).toEqual(new Uint8Array(await expected.arrayBuffer()));
  await history.redoAsync(history.revision);
  const redo = await planIfc4x3TextHistory(history, {});
  expect((await inspectIfc4x3TextSource(source, redo!))?.[0]?.text).toBe("'Newer wall'");
  const span = edits![0]!;
  const malformed = new Blob([bom, source.slice(0, span.start), "'Other one'", source.slice(span.end)]);
  expect(await spliceIfc4x3TextBlob(malformed, source, edits!, {})).toBeUndefined();
});
