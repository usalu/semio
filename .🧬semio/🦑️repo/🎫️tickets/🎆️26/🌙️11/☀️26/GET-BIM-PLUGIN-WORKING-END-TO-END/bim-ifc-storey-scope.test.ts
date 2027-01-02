import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import spec from "./bim-ifc-storey-scope.json";

test("the mounted Storey model rejects flattened levels, lost storeys and displaced columns", async () => {
  const { verifyIfcStoreyModelV1 } = await import("./bim-ifc-storey-model.ts");
  using db = new Database(":memory:");
  const oracle = db.query<{ ok: number }, [number, number, number, number]>("select abs(?1 - 3.2) <= 1e-8 and ?2 = 1 and abs(?3) <= 1e-8 and ?4 = 1 as ok");
  for (const [groundHeight, upperLevel, columnBaseOffset, count] of [[3.2, 1, 0, 1], [0, 1, 0, 1], [3.2, 0, 0, 1], [3.2, 1, 3.2, 1], [3.2, 1, 0, 0]]) {
    const model = {
      storeys: { [spec.groundId]: { level: 0, height: groundHeight }, ...(count ? { [spec.upperId]: { level: upperLevel } } : {}) },
      columns: { [spec.groundColumnId]: { storey: spec.groundId }, [spec.upperColumnId]: { storey: spec.upperId, position: { x: 0, y: 0 }, base_offset: columnBaseOffset, top: { Unconnected: { height: 2.4 } } } },
    };
    if (oracle.get(groundHeight, upperLevel, columnBaseOffset, count)?.ok) expect(verifyIfcStoreyModelV1(model)).toEqual(spec.measurements);
    else expect(() => verifyIfcStoreyModelV1(model)).toThrow();
  }
});

test("scoped evidence requires every fixture and locale with exact measurements", async () => {
  const { checkIfcStoreyResultsV1 } = await import("./bim-ifc-storey-proof.ts");
  const rows = ["en", "de"].flatMap(language => spec.fixtures.map(fixture => ({ language, fixture: fixture.kind, measurements: spec.measurements })));
  expect(checkIfcStoreyResultsV1(rows)).toEqual(rows);
  expect(() => checkIfcStoreyResultsV1(rows.slice(1))).toThrow();
  expect(() => checkIfcStoreyResultsV1(rows.map(row => ({ ...row, measurements: { ...row.measurements, groundHeight: 3200 } })))).toThrow();
});

test("fixture hashes and browser dependency closure match the captured scope", async () => {
  const { ifcStoreyScopeFilesV1, ifcStoreyProofV1 } = await import("./bim-ifc-storey-proof.ts");
  const { captureScopedBrowserSuiteV1 } = await import("./bim-scoped-browser-suite.ts");
  const { default: runtimeSpec } = await import("./bim-ifc-storey-spec.ts");
  expect(runtimeSpec).toEqual(spec);
  const names = ["ifc-storey-placement-no-elevation.ifc", "ifc-storey-placement-rotated.ifc", "ifc-storey-placement-rotated-mm.ifc"];
  for (const [index, fixture] of spec.fixtures.entries()) {
    const bytes = await Bun.file(new URL(names[index]!, import.meta.url)).bytes();
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(fixture.sha256);
  }
  const suite = await captureScopedBrowserSuiteV1({
    folder: join(import.meta.dirname, "🗑️generated"), sourceRoot: process.cwd(),
    supportRoot: import.meta.dirname, paths: ifcStoreyScopeFilesV1,
  });
  try {
    expect(suite.manifest.files.slice(-ifcStoreyScopeFilesV1.length).map(file => file.path)).toEqual([...ifcStoreyScopeFilesV1]);
    const browser = await import(pathToFileURL(join(suite.root, "bim-ifc-storey-browser.ts")).href);
    expect(typeof browser.ifcStoreyBrowserV1).toBe("function");
    expect(await suite.verify()).toBe(true);
  } finally {
    await suite.close();
  }
  await expect(ifcStoreyProofV1("0".repeat(64), "1".repeat(64), AbortSignal.timeout(10000))).rejects.toThrow("requires an existing sealed candidate build receipt");
});
