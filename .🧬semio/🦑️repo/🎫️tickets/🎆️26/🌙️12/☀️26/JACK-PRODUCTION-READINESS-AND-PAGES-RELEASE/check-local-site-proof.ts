import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { pathToFileURL } from "node:url";

const checkout = process.argv[2];
assert(checkout && isAbsolute(checkout));
const sessionRoute = process.argv[3] === "--session";
const stage = sessionRoute ? undefined : process.argv[3];
const resolvedStage = new Set<string>();
if (stage) {
  const { existsSync } = await import("node:fs");
  const { dirname, relative, resolve } = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const stagedTree = join(stage, "tree");
  const missing = new Set(JSON.parse(await readFile(join(stage, "stage.json"), "utf8")).deletes);
  const local = (root: string, file: string) => {
    const path = relative(root, file);
    return path && path !== ".." && !path.startsWith("../") && !isAbsolute(path) ? path : undefined;
  };
  Bun.plugin({
    name: "local-site-proof-smoke",
    setup(builder) {
      builder.onResolve({ filter: /^(?:file:|[./])/u }, args => {
        const requested = args.path.startsWith("file:") ? fileURLToPath(args.path) : resolve(dirname(args.importer), args.path);
        const workspacePath = local(stagedTree, requested) ?? local(checkout, requested);
        if (!workspacePath) return;
        assert(!missing.has(workspacePath), "Unexpected import of deleted source " + workspacePath);
        const candidate = join(stagedTree, workspacePath);
        const original = join(checkout, workspacePath);
        if (existsSync(candidate)) {
          resolvedStage.add(workspacePath);
          return { path: candidate };
        }
        if (existsSync(original)) return { path: original };
      });
    },
  });
}
const source = (path: string) => pathToFileURL(join(checkout, path)).href;
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const { withLocalSiteBrowserGroupV1 } = await import(source(plugin + "/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts"));
assert.equal(typeof withLocalSiteBrowserGroupV1, "function");
if (sessionRoute) {
  const { LocalSiteSessionScript } = await import(source(plugin + "/📇️registry/🎮️playground/🧭️session/🌐️static-site/📤️.ts"));
  assert.equal(typeof LocalSiteSessionScript.prototype.run, "function");
  const { buildLocalSiteV1 } = await import(source("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts"));
  assert.equal(typeof buildLocalSiteV1, "function");
  const { LocalSiteBuildScript } = await import(source("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts"));
  assert.equal(typeof LocalSiteBuildScript.prototype.run, "function");
}
const owner = plugin + "/📦️model/📸️local-site-proof/🟦️.ts";
const { withLocalSiteSourceProofV1 } = await import(source(owner));
if (stage) {
  assert(resolvedStage.has(owner), "The staged proof owner must be used");
  assert(resolvedStage.has(plugin + "/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts"), "The staged importer must be used");
}
const { cargoProvenanceRowsDigestV1 } = await import(source(
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts",
));
const { captureCheckoutSnapshotV1 } = await import(source("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const fixture = await mkdtemp(join(import.meta.dirname, "🗑️generated", "p"));
const workspace = join(fixture, "work");
const priorCache = process.env.SEMIO_LAND_CACHE;
process.env.SEMIO_LAND_CACHE = fixture;
try {
  await mkdir(workspace);
  const file = join(workspace, "owner.txt"), content = "owned source\n";
  await writeFile(file, content);
  const rows = [["owner.txt", createHash("sha256").update(content).digest("hex")]];
  const sourceTreeDigest = cargoProvenanceRowsDigestV1(rows);
  const signal = new AbortController().signal;
  let rechecks = 0;
  const model = {
    intent: { mode: "release" },
    receipt: { profile: "release", sourceTreeDigest },
    sources: { rows, sourceTreeDigest },
    recheck: async () => { rechecks++; },
  };
  await assert.rejects(withLocalSiteSourceProofV1(workspace, [model], "a".repeat(12), signal, async () => {
    assert.fail("Short snapshots must be refused before the build");
  }), /Full local-site source snapshot digest required/u);
  await assert.rejects(withLocalSiteSourceProofV1(workspace, [{ ...model, receipt: { ...model.receipt, profile: "prototype" } }], undefined, signal, async () => {
    assert.fail("A nonrelease receipt must be refused before the build");
  }), /Held release models and matching source evidence required/u);
  const published = await withLocalSiteSourceProofV1(workspace, [model], undefined, signal, async recheck => {
    await recheck();
    return "bound";
  });
  assert.equal(published, "bound");
  assert.equal(rechecks, 3);
  const snapshot = await captureCheckoutSnapshotV1({
    workspace, state: join(fixture, "state"), entries: ["owner.txt"], signal, settle: false,
  });
  assert.match(snapshot.digest, /^[0-9a-f]{64}$/u);
  assert.notEqual(snapshot.digest, sourceTreeDigest);
  await assert.rejects(withLocalSiteSourceProofV1(workspace, [model], undefined, signal, async () => {
    await writeFile(file, "changed");
  }), /Component provenance differs from checkout/u);
  const fromSnapshot = await withLocalSiteSourceProofV1(workspace, [model], snapshot.digest, signal, async recheck => {
    await recheck();
    assert.equal(await readFile(file, "utf8"), "changed");
    assert.equal(await readFile(join(snapshot.root, "owner.txt"), "utf8"), content);
    return "bound snapshot";
  });
  assert.equal(fromSnapshot, "bound snapshot");
  console.log("The production local-site reader rejects live source drift and accepts a verified managed snapshot with the distinct full checkout digest.");
} finally {
  if (priorCache === undefined) delete process.env.SEMIO_LAND_CACHE;
  else process.env.SEMIO_LAND_CACHE = priorCache;
  await rm(fixture, { recursive: true, force: true });
}
