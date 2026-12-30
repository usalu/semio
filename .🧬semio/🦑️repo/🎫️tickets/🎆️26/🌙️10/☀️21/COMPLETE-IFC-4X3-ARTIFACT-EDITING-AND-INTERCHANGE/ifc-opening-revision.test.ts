/** 🧷 Confirms that an intervening IFC event blocks a prepared opening edit. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-opening-revision-cases.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const load = (path: string) => import(pathToFileURL(resolve(root, path)).href);
const { parseIfc4x3Step } = await load("🚪️io/step.ts");
const { runIfcIoSteps } = await load("🚪️io/control.ts");
const { IfcEditHistory } = await load("🧬️schema/🧬️mutations/🟦️.ts");
const { editIfc4x3WallOpeningSteps } = await load("🧬️schema/🏗️authoring/wall.ts");

test("a completed intervening event refuses a prepared opening diff and never stages it", async () => {
  const snapshot = await parseIfc4x3Step(await readFile(new URL("./" + vector.source, import.meta.url), "utf8"));
  const history = await IfcEditHistory.create(snapshot, "persistedLocal");
  const expected = history.revision;
  const retained = await history.readSnapshot();
  const diff = await runIfcIoSteps(editIfc4x3WallOpeningSteps(retained, {
    hostId: BigInt(vector.host), openingId: BigInt(vector.opening), ...vector.edit,
  }), {}, "opening-revision-proof");
  expect(diff.entities?.modified.length).toBeGreaterThan(0);
  await history.executeAsync({ mutation: "applyDiff", diff: { entities: { modified: [{
    id: BigInt(vector.host), diff: { args: { modified: [{ index: 2, value: { kind: "string", value: vector.concurrentName } }] } },
  }] } } }, expected, {});
  const committedSnapshot = await history.readSnapshot(), committedRevision = history.revision;
  let staged = false;
  await expect(history.executeAsync({ mutation: "applyDiff", diff }, expected, {}, async () => { staged = true; })).rejects.toThrow();
  expect(staged).toBe(false);
  expect(history.revision).toBe(committedRevision);
  expect(await history.readSnapshot()).toEqual(committedSnapshot);
  expect(committedSnapshot.entities.find(row => String(row.id) === vector.opening)).toEqual(retained.entities.find(row => String(row.id) === vector.opening));
});
