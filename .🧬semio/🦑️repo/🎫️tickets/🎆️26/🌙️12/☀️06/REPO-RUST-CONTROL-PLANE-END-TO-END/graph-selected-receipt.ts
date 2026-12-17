import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "graph-selected-receipt.json"), "utf8"));
const { withSelectedGraphAuthorityV1 } = await import(pathToFileURL(resolve(process.argv[2]!)).href);
const generated = join(here, "🗑️generated");
mkdirSync(generated, { recursive: true });
const staging = mkdtempSync(join(generated, "graph-receipt-"));
const receipt = join(staging, "authority.json");
const module = fixture.current;
const old = { ...module, implementation: "d".repeat(64) };
const document = (authority = module, version = fixture.version) => JSON.stringify({
  version, module: authority, membership: "1".repeat(64), graph: "2".repeat(64), observations: [],
});
const rows: [string, number][] = [];
try {
  for (const row of fixture.cases) {
    rmSync(receipt, { force: true });
    const text = row.header === "old" ? document(old)
      : row.header === "version" ? document(module, 3)
      : row.header === "publication" ? document({...module, publication: "e".repeat(64)})
      : row.header === "invalid" ? document().slice(0, 40)
      : row.header === "invalid-tail" ? document().slice(0, -2)
      : row.header === "oversize" ? document() + " ".repeat(fixture.maximumBytes)
      : row.header === "last-current" ? '{"module":' + JSON.stringify(old) + ',' + document().slice(1)
      : document();
    if (row.header === "link") {
      if (process.platform === "win32") continue;
      const target = join(staging, "target.json");
      writeFileSync(target, text);
      symlinkSync(target, receipt);
    } else writeFileSync(receipt, text);
    let observations = 0, checks = 0;
    const controller = new AbortController();
    const check = () => {
      controller.signal.throwIfAborted();
      if (++checks === 5 && row.header === "replaced") {
        const replacement = join(staging, "incoming.json");
        writeFileSync(replacement, document(old));
        renameSync(replacement, receipt);
      }
    };
    if (row.header === "cancelled") controller.abort(new Error("cancelled fixture"));
    const call = () => withSelectedGraphAuthorityV1(receipt, {
      maximumBytes: fixture.maximumBytes, chunkBytes: fixture.chunkBytes, version: fixture.version, module, check,
    }, () => {
      if (row.header === "current") assert.ok(checks < 10, "current reader was admitted after the prefix alone");
      if (row.header === "last-current") assert.ok(checks >= 10, "noncanonical prefix used the complete bounded receipt");
      for (let at = 0; at < fixture.observations; at++) observations++;
      try { assert.deepEqual(JSON.parse(readFileSync(receipt, "utf8")), JSON.parse(text), row.id); }
      catch (error) { if (error instanceof SyntaxError) return undefined; throw error; }
      return "authenticating";
    });
    if (row.header === "cancelled") await assert.rejects(call, /cancelled fixture/u);
    else assert.equal(await call(), row.expectProbes === 0 || row.header === "invalid-tail" ? undefined : "authenticating", row.id);
    assert.equal(observations, row.expectProbes, row.id);
    rows.push([row.id, observations]);
  }
  console.log(JSON.stringify(rows));
} finally {
  rmSync(staging, { recursive: true, force: true });
}
