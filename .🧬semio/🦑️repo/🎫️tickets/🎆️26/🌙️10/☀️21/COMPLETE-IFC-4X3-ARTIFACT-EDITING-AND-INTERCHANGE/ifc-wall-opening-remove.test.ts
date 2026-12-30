import { readFile } from "node:fs/promises";
import { expect, test } from "bun:test";
import { removeWallOpeningDiff } from "./ifc-wall-opening-remove-candidate.ts";
const root = process.cwd();
const base = root + "/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const { parseIfc4x3Step } = await import(base + "/🚪️io/step.ts");
const { applyIfcDiff } = await import(base + "/🧬️schema/🔺️diff/🟦️.ts");
const { IfcEditHistory } = await import(base + "/🧬️schema/🧬️mutations/🟦️.ts");
const { planIfc4x3SourceHistory, inspectIfc4x3Source, spliceIfc4x3SourceBlob } = await import(base + "/🧪️prototype/source-edits.ts");
const fixture = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8");
const cases = JSON.parse(await readFile(new URL("./ifc-wall-opening-remove-cases.json", import.meta.url), "utf8"));
const opening = BigInt(cases.openingId), host = BigInt(cases.hostId);
const insert = (record: string) => fixture.replace("ENDSEC;\nEND-ISO-10303-21;", record + "\nENDSEC;\nEND-ISO-10303-21;");

test("removes only the opening and its void relation while retaining the host", async () => {
  const source = await parseIfc4x3Step(fixture), original = structuredClone(source);
  const result = await removeWallOpeningDiff(source, opening, {}, host);
  expect(result.hostId).toBe(host);
  expect(result.diff.entities.removed.map(row => String(row.id))).toEqual(cases.removed);
  const next = applyIfcDiff(source, result.diff);
  expect(source).toEqual(original);
  expect(next.entities).toEqual(original.entities.filter(row => !cases.removed.includes(String(row.id))));
  for (const id of cases.retained) expect(next.entities.some(row => String(row.id) === id)).toBe(true);
  expect(4 * 0.2 * 3 - 1 * 0.2 * 1).toBeCloseTo(cases.hostVolumeBefore);
  expect(4 * 0.2 * 3).toBeCloseTo(cases.hostVolumeAfter);
  expect(fixture).toContain("#25=IFCRELCONTAINEDINSPATIALSTRUCTURE");
});

test("eligible source splice preserves all adjacent original record bytes and undo restores source", async () => {
  const text = fixture.replace(/\n/g, "\r\n").replace("DATA;", "DATA;\r\n/* retained café 🏗 */");
  const original = new Blob(["\uFEFF", text]);
  const history = await IfcEditHistory.create(await parseIfc4x3Step(text));
  const revision = history.revision;
  const result = await removeWallOpeningDiff(await history.readSnapshot({}), opening, {}, host);
  await history.executeAsync({ mutation: "applyDiff", diff: result.diff }, revision);
  const plan = await planIfc4x3SourceHistory(history, {}); expect(plan).toBeDefined();
  const edits = await inspectIfc4x3Source(text, plan!, {}); expect(edits).toBeDefined();
  const output = await spliceIfc4x3SourceBlob(original, text, edits!, {}); expect(output).toBeDefined();
  const exported = await output!.text();
  for (const line of text.split("\r\n")) if (/^#(?!33=|34=)\d+=/.test(line)) expect(exported).toContain(line + "\r\n");
  expect(exported).toContain("/* retained café 🏗 */");
  expect(Array.from(new Uint8Array(await output!.arrayBuffer()).slice(0, 3))).toEqual([239, 187, 191]);
  expect(await parseIfc4x3Step(exported)).toEqual(history.snapshot);
  await history.undoAsync(history.revision);
  const undoPlan = await planIfc4x3SourceHistory(history, {}); expect(undoPlan).toBeDefined();
  const undoEdits = await inspectIfc4x3Source(text, undoPlan!, {}); expect(undoEdits).toBeDefined();
  const undone = await spliceIfc4x3SourceBlob(original, text, undoEdits!, {}); expect(undone).toBeDefined();
  expect(new Uint8Array(await undone!.arrayBuffer())).toEqual(new Uint8Array(await original.arrayBuffer()));
});

test("refuses foreign host, fills, unknown inbound references, duplicates and cancellation", async () => {
  const source = await parseIfc4x3Step(fixture);
  await expect(removeWallOpeningDiff(source, opening, {}, 20n)).rejects.toThrow();
  for (const record of [
    "#35=IFCRELFILLSELEMENT('0LLLLLLLLLLLLLLLLLLLLL',$,$,$,#33,#21);",
    "#35=IFCLOCALPLACEMENT(#33,#2);",
    "#35=IFCRELVOIDSELEMENT('0LLLLLLLLLLLLLLLLLLLLL',$,$,$,#21,#33);",
    "#33=IFCCARTESIANPOINT((0.,0.,0.));",
  ]) await expect((async () => removeWallOpeningDiff(await parseIfc4x3Step(insert(record)), opening, {}, host))()).rejects.toThrow();
  const abort = new AbortController(); abort.abort();
  await expect(removeWallOpeningDiff(source, opening, { signal: abort.signal }, host)).rejects.toThrow();
});

test("cancellation during original-reference scanning preserves the complete request source", async () => {
  const count = 1500;
  const records = Array.from({ length: count }, (_, index) => "#" + (100 + index) + "=IFCCARTESIANPOINT((0.,0.,0.));");
  const source = await parseIfc4x3Step(insert(records.join("\n")));
  const before = structuredClone(source);
  const control = new AbortController();
  let scanning = false;
  await expect(removeWallOpeningDiff(source, opening, {
    signal: control.signal,
    progress: event => {
      if (event.phase === "opening-remove-relations" && event.completed >= 1024) {
        scanning = true;
        control.abort();
      }
    },
  }, host)).rejects.toThrow();
  expect(scanning).toBe(true);
  expect(source).toEqual(before);
});

test("removing one cut from a wall preserves the other cut and its own relationship", async () => {
  const carrier = await readFile(new URL("./ifc-wall-two-openings.ifc", import.meta.url), "utf8");
  const original = await parseIfc4x3Step(carrier);
  const { diff, hostId } = await removeWallOpeningDiff(original, 33n);
  expect(hostId).toBe(21n);
  const next = applyIfcDiff(original, diff);
  expect(next.entities.filter(row => row.name === "IFCOPENINGELEMENT").map(row => row.id)).toEqual([42n]);
  expect(next.entities.filter(row => row.name === "IFCRELVOIDSELEMENT").map(row => row.id)).toEqual([43n]);
  const { extractIfc4x3Triangles } = await import(base + "/🚪️io/geometry.ts");
  const result = await extractIfc4x3Triangles(next, { batchSize: 4096, booleanEvaluation: { maxWork: 8_000_000 } });
  expect(result.diagnostics.map(({ code, entityIds }) => ({ code, entityIds }))).toEqual([{ code: "geometry.unbound-item", entityIds: [30n] }]);
  const mesh = result.artifact!.find(item => item.productId === hostId)!;
  let volume = 0;
  for (let index = 0; index < mesh.indices.length; index += 3) {
    const [a, b, c] = mesh.indices.slice(index, index + 3).map((id: number) => mesh.positions[id]);
    volume += a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
  }
  expect(Math.abs(volume) / 6).toBeCloseTo(2.35, 8);
});
