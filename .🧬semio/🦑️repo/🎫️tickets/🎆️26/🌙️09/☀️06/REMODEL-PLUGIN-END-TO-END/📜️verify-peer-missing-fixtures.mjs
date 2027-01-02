import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const mode = process.argv[2] ?? "inspect";
assert(["inspect", "restore"].includes(mode));
const root = process.cwd();
const scan = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
  join(import.meta.dir, "📜️audit-remodel-rust-module-paths.mjs"), "--includes",
  "🧰️framework/🔨️modules", "🧰️framework/🛍️products/💻️os", "✏️s/🔌️plugins/📸️remodel", "✏️s/🔌️plugins/🗄️stdio",
], { stdout: "pipe", stderr: "inherit" });
const extract = raw => {
  const match = raw.match(/^\{/mu);
  if (!match) throw Error("The repo command returned no report");
  const text = raw.slice(match.index, raw.lastIndexOf("}") + 1);
  return JSON.parse(text);
};
const [raw, status] = await Promise.all([new Response(scan.stdout).text(), scan.exited]);
assert.equal(status, 0);
const missing = extract(raw).unresolved;
const paths = [...new Set(missing.filter(({ path }) => /\.(json|tsv)$/u.test(path) && !path.includes("\\"))
  .map(({ file, path }) => relative(root, resolve(dirname(file), path)))
  .filter(path => !isAbsolute(path) && !path.startsWith("../") && !/preview-remap\.json|name-parts-cases\.json/u.test(path)))].sort().filter(path => !process.argv[3] || path.includes(process.argv[3]));

async function readPeer(origin) {
  const child = Bun.spawn(["repo", "fleet", "mesh", "call", origin, "read",
    "--input=" + JSON.stringify({ paths }), "--language=en", "--json",
  ], { stdout: "pipe", stderr: "inherit" });
  const [report, status] = await Promise.all([new Response(child.stdout).text(), child.exited]);
  assert.equal(status, 0, "The read failed on " + origin);
  const response = extract(report);
  assert.equal(response.target, origin);
  assert.equal(response.ok, true);
  return new Map(response.result.rows.map(row => [row.path, row]));
}

const digest = data => createHash("sha256").update(data).digest("hex");
if (paths.length) {
  const [first, second] = await Promise.all(["g1-m14", "g1-server"].map(readPeer));
  let exact = 0;
  for (const path of paths) {
    const a = first.get(path), b = second.get(path);
    if (!a?.base64 || !b?.base64 || a.sha256 !== b.sha256 || a.base64 !== b.base64) {
      console.log(JSON.stringify({ path, custody: "not verified", peers: [a, b].map(row => row?.error ?? (row?.base64 ? "present" : "not returned")) }));
      continue;
    }
    const content = Buffer.from(a.base64, "base64");
    assert.equal(digest(content), a.sha256);
    if (mode === "restore") {
      await mkdir(dirname(path), { recursive: true });
      try {
        await writeFile(path, content, { flag: "wx" });
      } catch (error) {
        if (error.code !== "EEXIST") throw error;
      }
      assert.equal(digest(await readFile(path)), a.sha256, "The live file has another authored revision");
    }
    exact++;
    console.log(JSON.stringify({ path, sha256: a.sha256, bytes: content.length, custody: "two identical peers" }));
  }
  console.log(JSON.stringify({ mode, scanned: paths.length, exact }));
}
