import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { frameworkOsViteArtifactPathsV1, frameworkOsViteArtifactInputsV1 } from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { browserToolDeliveriesV1 } from "../../../🌐️browser-tools/🟦️.ts";
import { nativeBrowserSiteInputsV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("the selected Remodel browser inputs map to the exact registered producers", () => {
  const root = join(tmpdir(), "browser-site-products");
  const shared = frameworkOsViteArtifactInputsV1(root, { version: 1, mode: "release", renderer: "react", command: "build", engines: "none" });
  const { flow } = frameworkOsViteArtifactPathsV1(root, "release");
  const registered = browserToolDeliveriesV1(root, "release");
  const selected = registered.filter(row => fixture.engineIds.includes(row.id));
  const inputs = [...shared.filter(row => row.path !== flow), ...selected.map(row => row.request)];
  const plan = nativeBrowserSiteInputsV1(root, inputs);
  expect(plan.engines).toEqual(fixture.engineIds);
  expect(plan.canvas).toHaveLength(fixture.canvasOutputs);
  const database = new Database(":memory:");
  try {
    const kinds: Record<string, typeof inputs> = {
      "missing-runtime-tree": inputs.filter(row => row.path !== plan.canvas[0]!.path),
      "wrong-owner": [{ ...inputs[0]!, owner: "foreign" }, ...inputs.slice(1)],
      "duplicate-asset": [inputs[0]!, ...inputs],
      "unregistered-asset": [...inputs, { ...inputs[0]!, path: join(root, "unregistered") }],
    };
    const expected = JSON.stringify(inputs.map(({ path, owner }) => ({ path, owner })));
    const oracle = database.query("SELECT COUNT(*) = ?1 AND COUNT(DISTINCT value) = ?1 AND SUM(value IN (SELECT value FROM json_each(?2))) = ?1 AS bound FROM json_each(?3)");
    expect(oracle.get(inputs.length, expected, expected)).toEqual({ bound: 1 });
    for (const kind of fixture.refusals) {
      const bad = kinds[kind]!;
      expect(oracle.get(inputs.length, expected, JSON.stringify(bad.map(({ path, owner }) => ({ path, owner }))))).toEqual({ bound: 0 });
      expect(() => nativeBrowserSiteInputsV1(root, bad), kind).toThrow();
    }
  } finally { database.close(); }
});
