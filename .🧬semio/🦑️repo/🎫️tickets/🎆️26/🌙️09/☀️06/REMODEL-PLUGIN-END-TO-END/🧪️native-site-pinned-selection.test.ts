import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import fixture from "./🧫️native-site-pinned-selection.json";

test("the native site consumes its owned frozen source with or without a caller-selected digest", async () => {
  const path = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts");
  const workspace = "/workspace", cut = { sourceRoot: "/cut", sourceDigest: "a".repeat(64) };
  const actual = {}, control = {}, current = { lane: {}, control }, foreign = { lane: {}, control };
  const selection = (value: string | null) => value === null ? {} : { componentSource: value === "current" ? cut.sourceDigest : "b".repeat(64) };
  const db = new Database(":memory:");
  try {
    const oracle = db.query<{ allowed: number }, [string, string | null, string | null]>(
      "SELECT ((?1 = 'standalone' AND ?3 IS NULL) OR (?1 = 'native' AND coalesce(?3 = 'current', 0) AND (?2 IS NULL OR ?2 = ?3))) AS allowed",
    );
    for (const row of fixture) {
      expect(Boolean(oracle.get(row.route, row.requested, row.held)?.allowed), row.case).toBe(row.admit);
      const api = await loadProductFunctionsV1(path, ["requirePinnedLocalSiteSelectionV1"], {
        readNativeCallerAuthorityV1: () => ({
          original: { arguments: [row.route], buildMode: "release" }, role: "build-orchestration",
          repositoryRoot: workspace, originalRoot: workspace, sourceRoot: workspace, codeRoot: workspace,
        }),
        nativeBrowserSiteSelectionV1: () => row.route === "native" ? selection(row.requested) : undefined,
        requireFrozenReleaseSourceLaneV1: (invocation: unknown, lane: unknown, phase: unknown) => {
          if (invocation !== actual || lane !== current.lane || phase !== control) throw Error("Foreign frozen lane");
          return cut;
        },
      });
      const pinned = row.held === "current" ? current : row.held === "foreign" ? foreign : undefined;
      const run = () => api.requirePinnedLocalSiteSelectionV1(actual, pinned);
      if (row.admit) expect(run(), row.case).toBe(row.held ? cut : undefined);
      else expect(run, row.case).toThrow();
    }
  } finally { db.close(); }
});


test("automatic native selection retains the issued checkout after the shared source changes", async () => {
  const repo = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
  const files = await import("node:fs/promises"), { join } = await import("node:path");
  const { privateRepositoryWorkspaceV1 } = await import(join(repo,"🧪️testing/🧫️private-repository/🟦️.ts"));
  const { withFrozenReleaseSourceLaneV1 } = await import(join(repo,"⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts"));
  const { requirePinnedLocalSiteSelectionV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts"));
  const processRoot = resolve("🧰️framework/🔨️modules/🏃️process");
  const { withCheckoutSnapshotV1, retireCheckoutSnapshotV1 } = await import(join(processRoot,"🏗️build/📸️checkout-snapshot/🟦️.ts"));
  const { createIssuedResourceControlV1 } = await import(join(processRoot,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
  const repository = await privateRepositoryWorkspaceV1();
  const workspace = repository.root, name = "site-release.txt", live = join(workspace,name);
  const bytes = "issued release source";
  await files.writeFile(live,bytes);
  const previousMode=process.env.SEMIO_BUILD_MODE;
  process.env.SEMIO_BUILD_MODE="release";
  try {
    await repository.invoke(async invocation => {
      const control = createIssuedResourceControlV1(invocation,"test:release-site-automatic-source",0);
      const parent=await files.mkdtemp(join(import.meta.dir,"🗑️generated/cut-lane-"));
      const previous=process.env.SEMIO_LAND_CACHE;
      process.env.SEMIO_LAND_CACHE=parent;
      try {
        const snapshot = await withCheckoutSnapshotV1({
          workspace, entries: [name], retention: { minimumFreeBytes: 1 }, settle: false, signal: control.signal,
        }, async cut => cut);
        await files.writeFile(live,"later workspace edit");
        let retired: Parameters<typeof requirePinnedLocalSiteSelectionV1>[1];
        await withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control,async lane=>{
          const pinned = { lane,control };
          const held = requirePinnedLocalSiteSelectionV1(invocation,pinned);
          expect(held?.sourceDigest).toBe(snapshot.digest);
          expect(await files.readFile(join(held!.sourceRoot,name),"utf8")).toBe(bytes);
          expect(await files.readFile(live,"utf8")).toBe("later workspace edit");
          retired = pinned;
        });
        expect(()=>requirePinnedLocalSiteSelectionV1(invocation,retired)).toThrow("Live frozen release source custody");
        await retireCheckoutSnapshotV1({workspace,id:snapshot.id});
      } finally {
        if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;
        else process.env.SEMIO_LAND_CACHE=previous;
        await files.rm(parent,{recursive:true,force:true});
      }
    }, { arguments: ["dev","browser-site","sample","release"] });
  } finally {
    if(previousMode===undefined)delete process.env.SEMIO_BUILD_MODE;
    else process.env.SEMIO_BUILD_MODE=previousMode;
  }
},30000);
