import { expect, test } from "bun:test";
import { randomUUID } from "node:crypto";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { BIM_PAGES_BUDGET_PATHS_V1, sealBimPagesCandidateV1 } from "./pages-install.ts";
import { openCandidate, writeCandidate } from "./site/compact-candidate.mjs";
import fixture from "./site/pages-receipt-1229.json";
import budgetVectors from "./pages-candidate-budget.vectors.json";

const hash = (bytes: string | Buffer) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");

async function candidate(run: (root: string) => Promise<void>, alterAsset = false, overrides: Record<string, unknown> = {}) {
  const temp = join(import.meta.dirname, "🗑️generated");
  await mkdir(temp, { recursive: true });
  const root = join(temp, "cr-" + randomUUID().slice(0, 8));
  const large = Buffer.alloc(fixture.largeBytes, 7);
  const module = fixture.trees[0]!.slice(1) + "🏬️bim/";
  const asset = ["🖼️assets.cccccccccccccccc", "nested-".repeat(4) + "long", "a".repeat(110) + ".glb"].join("/");
  const release = JSON.stringify({ trees: fixture.trees, large: { [fixture.largePath]: hash(large) } });
  const files = new Map<string, string | Buffer>([
    ["index.html", "<html>Candidate</html>"],
    [".nojekyll", ""],
    ["storage-worker.js", "/* test worker */"],
    ...fixture.trees.map(tree => [tree.slice(1) + "leaf.txt", "asset"] as const),
    [asset, "long logical asset"],
    [fixture.largePath.slice(1), alterAsset ? Buffer.alloc(fixture.largeBytes, 8) : large],
    ["release.json", release],
    [module + "🧾️receipt.json", JSON.stringify({ schema: "semio.plugin.component-receipt/v1", pluginId: "bim", packageId: "semio:bim", profile: "release", target: "wasm32-wasip2", wasmSha256: fixture.moduleDigest, wasmBytes: 8, semanticDescriptorSha256: "1".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: "2".repeat(64), provenanceSha256: "3".repeat(64), ...overrides }, null, 2) + "\n"],
    [module + "🧾️transpile.json", JSON.stringify({ rawComponentSha256: fixture.moduleDigest, transpile: { files: [{ path: "component.core.wasm" }] } })],
  ]);
  expect(join(root, asset).length).toBeGreaterThan(256);
  await writeCandidate(root, [...files].map(([path, value]) => ({ path, source: Buffer.from(value) })));
  try { await run(root); } finally { await rm(root, { recursive: true, force: true }); }
}

test("immutable candidate gets the same logical ownership receipt without materializing long paths", () => candidate(async root => {
  const seal = await sealBimPagesCandidateV1(root, fixture.moduleDigest);
  const bytes = await readFile(join(root, ".semio-site.json"));
  expect(seal.receiptSha256).toBe(hash(bytes));
  const receipt = JSON.parse(bytes.toString("utf8"));
  const file = (await openCandidate(root)).entries.find(entry => entry.path === fixture.largePath.slice(1));
  expect(file?.sha256).toBe(hash(Buffer.alloc(fixture.largeBytes, 7)));
  expect(receipt.files).toContainEqual({ path: fixture.largePath.slice(1), bytes: fixture.largeBytes, sha256: file?.sha256 });
  expect(receipt.files).toHaveLength(seal.files);
  await expect(sealBimPagesCandidateV1(root, fixture.moduleDigest)).rejects.toThrow();
}));

test("component and immutable asset drift refuse sealing without a receipt", async () => {
  await candidate(async root => {
    await expect(sealBimPagesCandidateV1(root, "b".repeat(64))).rejects.toThrow("component");
    await expect(readFile(join(root, ".semio-site.json"))).rejects.toThrow();
  });
  await candidate(async root => {
    await expect(sealBimPagesCandidateV1(root, fixture.moduleDigest)).rejects.toThrow("asset");
    await expect(readFile(join(root, ".semio-site.json"))).rejects.toThrow();
  }, true);
});

test("candidate backing object drift refuses sealing without a receipt", () => candidate(async root => {
  const view = await openCandidate(root);
  await writeFile(view.backingPath("index.html"), "<html>Tampered!</html>");
  await expect(sealBimPagesCandidateV1(root, fixture.moduleDigest)).rejects.toThrow("object mismatch");
  await expect(readFile(join(root, ".semio-site.json"))).rejects.toThrow();
}));


test("sealing refuses nonrelease, wrong-target and wrong-package receipts", async () => {
  for (const fields of [{ profile: "prototype" }, { profile: undefined }, { target: "wasm32-unknown-unknown" }, { packageId: "semio:other" }, { pluginId: "other" }, { schema: "invalid" }]) {
    await candidate(async root => {
      await expect(sealBimPagesCandidateV1(root, fixture.moduleDigest)).rejects.toThrow();
      await expect(readFile(join(root, ".semio-site.json"))).rejects.toThrow();
    }, false, fields);
  }
});


test("independent JSON schema accepts a valid prototype while the shipping boundary refuses it", async () => {
  const { default: Ajv } = await import("ajv");
  const schema = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json", "utf8"));
  const validate = new Ajv({ strict: false }).addSchema(schema).getSchema(`${schema.$id}#/$defs/ComponentReceiptV1`)!;
  const record = { schema: "semio.plugin.component-receipt/v1", pluginId: "bim", packageId: "semio:bim", profile: "prototype", target: "wasm32-wasip2", wasmSha256: fixture.moduleDigest, wasmBytes: 8, semanticDescriptorSha256: "1".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: "2".repeat(64), provenanceSha256: "3".repeat(64) };
  expect(validate(record)).toBe(true);
  expect(validate({ ...record, target: "wasm32-unknown-unknown" })).toBe(false);
  await candidate(async root => { await expect(sealBimPagesCandidateV1(root, fixture.moduleDigest)).rejects.toThrow(); }, false, { profile: "prototype" });
});

test("uses the selected source's total and per-file release limits when sealing", async () => {
  const cases = budgetVectors;
  for (const row of cases) await candidate(async root => {
    const source = await mkdtemp(join(import.meta.dirname, "🗑️generated", "policy-"));
    const [schema, declaration] = BIM_PAGES_BUDGET_PATHS_V1.map(path => join(source, path));
    try {
      await mkdir(dirname(schema!), { recursive: true });
      await mkdir(dirname(declaration!), { recursive: true });
      await writeFile(schema!, JSON.stringify({ "x-semio-host-limits": row.host }));
      await writeFile(declaration!, JSON.stringify({ budgetBytes: row.budgetBytes }));
      const view = await openCandidate(root);
      const total = view.entries.reduce((bytes, entry) => bytes + entry.bytes, 0);
      const largest = Math.max(...view.entries.map(entry => entry.bytes));
      using db = new Database(":memory:");
      const oracle = db.query(`select case
        when typeof(?1) != 'integer' or typeof(?2) != 'integer' or typeof(?3) != 'integer'
          or min(?1, ?2, ?3) <= 0 then 'invalid'
        when ?4 > ?1 or ?5 > min(?2, ?3) then 'budget'
        else 'seal' end as verdict`).get(row.host.maxFileBytes, row.host.maxTotalBytes, row.budgetBytes, largest, total) as { verdict: string };
      expect(oracle.verdict).toBe(row.verdict);
      const seal = sealBimPagesCandidateV1(root, fixture.moduleDigest, undefined, undefined, source);
      if (row.verdict === "seal") {
        expect((await seal).bytes).toBeLessThan(row.budgetBytes);
        return;
      }
      await expect(seal).rejects.toThrow(row.verdict === "invalid" ? "Invalid BIM Pages budget" : "exceeds the host budget");
      await expect(readFile(join(root, ".semio-site.json"))).rejects.toThrow();
    } finally { await rm(source, { recursive: true, force: true }); }
  });
});
