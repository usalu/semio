import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import { builtPluginModulesRootIn, developmentRuntimeRoot, playgroundSessionsRootV1 } from "../../../🟦️.ts";
import { serveInstanceLayoutV1, serveInstanceRootsV1, serveInstanceEnvironmentV1 } from "../../../🪪️instance/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { repositoryWasmPackageRequestV1 } from "@semio-tech/repo-lib/cargo";
import { browserProductRootsV1 } from "../../🟦️.ts";
import { sourceCutProductsRootV1 } from "../🟦️.ts";

test("source-cut product data projects distinct bounded roots", () => {
  const valid = new Ajv().compile(schema); const db = new Database(":memory:");
  try { const roots = fixture.valid.map(row => { expect(valid(row)).toBe(true); const actual = sourceCutProductsRootV1("/products",row); expect(actual).toBe(join("/products", "c", row.sourceDigest)); return actual; }); expect((db.query("select ? <> ? distinct_roots").get(...roots) as any).distinct_roots).toBe(1); for (const row of fixture.invalid) { expect(valid(row)).toBe(false); expect(() => sourceCutProductsRootV1("/products",row)).toThrow(); } expect(() => sourceCutProductsRootV1("relative",fixture.valid[0])).toThrow(); } finally { db.close(); }
});

test("browser module session and runtime roots share the exact isolated cut", () => {
  const live = browserProductRootsV1(process.cwd(), "prototype");
  const first = browserProductRootsV1(process.cwd(), "prototype", fixture.valid[0]);
  const second = browserProductRootsV1(process.cwd(), "prototype", fixture.valid[1]);
  for (const key of ["modules", "sessions", "runtime"] as const) { expect(first[key]).toContain(fixture.valid[0]!.sourceDigest); expect(second[key]).toContain(fixture.valid[1]!.sourceDigest); expect(first[key]).not.toBe(live[key]); expect(first[key]).not.toBe(second[key]); }
});

test("activation and Vite instance agree on the same cut", () => {
  const cut = fixture.valid[0], paths = browserProductRootsV1(process.cwd(), "prototype", cut);
  expect(builtPluginModulesRootIn(process.cwd(), "prototype", cut)).toBe(paths.modules);
  expect(playgroundSessionsRootV1(process.cwd(), "prototype", cut)).toBe(paths.sessions);
  expect(developmentRuntimeRoot(process.cwd(), "s", "prototype", "react", cut)).toBe(join(paths.runtime, "react", "s"));
  const instance = serveInstanceLayoutV1(process.cwd(), "fixture", "s", "prototype", cut), environment = serveInstanceEnvironmentV1(instance);
  expect(serveInstanceRootsV1(process.cwd(), "prototype", environment, cut)?.moduleRoot).toBe(instance.modules);
  expect(() => serveInstanceRootsV1(process.cwd(), "prototype", environment, fixture.valid[1])).toThrow();
});

test("Vite binds its serve roots to the selected cut", () => {
  const source = readFileSync(new URL("../../../../🏗️builder/🌐️vite/📦️release.ts", import.meta.url), "utf8");
  expect(source).toContain('semioRuntimeChannelV1("playground-cut-v1")');
  expect(source).toContain("readSourceCutViteChannelV1(cutChannel, repoRoot)");
  expect(source).toContain("sourceCutProductsRootV1(products, sourceCut)");
  expect(source).toContain("workspaceRoot = cutData?.workspaceRoot ?? repoRoot");
  expect(source).toContain("path.resolve(cutData?.sourceRoot ?? repoRoot, componentOwnerRootV1(target.cratePath))");
  expect(source).toContain("serveInstanceRootsV1(workspaceRoot, profile, process.env, sourceCut)");
  expect(source).toContain("builtPluginModulesRootIn(workspaceRoot, buildMode, sourceCut)");
  expect(source).toContain("playgroundSessionsRootV1(workspaceRoot, buildMode, sourceCut)");
});

test("managed Puzzle producer and Vite project the same source-cut artifact path", () => {
  const root=sourceCutProductsRootV1("/products",fixture.valid[0]), deliveries=frameworkOsEngineDeliveriesV1(root,{version:1,mode:"prototype",facet:"play"}), puzzle=deliveries.find(row=>row.id==="puzzle");
  expect(puzzle).toBeDefined(); expect(puzzle!.request).toEqual(repositoryWasmPackageRequestV1(root,{version:1,mode:"prototype",sourceOwner:puzzle!.sourceOwner})); expect(puzzle!.root.startsWith(root+"/")).toBe(true);
});

test("support publisher requires received cut before selecting its source and output", () => {
  const source = readFileSync(new URL("../../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts", import.meta.url), "utf8");
  expect(source).toContain("requireReceivedPlaygroundCutV1(this.invocation, cut)");
  expect(source).toContain("builtPluginModulesRootIn(this.repoRoot,mode,sourceCut)");
  expect(source).toContain("requirePreparedComponentDependencyRootV1(proof,this.invocation,control)");
  expect(source).toContain("requirePreview2DependencyIdentityV1(sourceRoot,dependencyRoot)");
  expect(source).toContain("ensurePreview2ShimVendorAt(vendor,dependencyRoot??sourceRoot)");
});
