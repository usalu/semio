import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

const expected = new Map([
  ["🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/📐️planar-preview/🧩️composite-solid/🦀️.rs", { bytes: 9109, sha256: "0506fdd25494113ac965f4cb91a3930dd5a16849aabfc7891bd03d1f7d9a167f" }],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-parts.rs", { bytes: 11766, sha256: "3f23c59841100fd96baa96384698e3933a7acf63e02bf0321a24d48cc1738178" }],
]);
const origin = process.argv[2] ?? "g1-m14";
assert(["g1-m14", "g1-server"].includes(origin));
const input = JSON.stringify({ paths: [...expected.keys()] });
const tool = Bun.spawn(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + input, "--language=en", "--json"], { stdout: "pipe", stderr: "pipe" });
const [raw, status] = await Promise.all([new Response(tool.stdout).text(), tool.exited]);
assert.equal(status, 0, "The peer read failed");
const first = raw.startsWith("{") ? 0 : raw.indexOf("\n{") + 1;
const response = JSON.parse(raw.slice(first, raw.lastIndexOf("}") + 1));
assert.equal(response.origin ?? response.target, origin);
assert.equal(response.ok, true);
const rows = new Map(response.result.rows.map(row => [row.path, row]));
assert.equal(rows.size, expected.size);
const digest = data => createHash("sha256").update(data).digest("hex");
const verified = [];
for (const [path, receipt] of expected) {
  const row = rows.get(path);
  assert(row?.base64 && !row.error, "The peer file is missing");
  const content = Buffer.from(row.base64, "base64");
  assert.equal(content.length, receipt.bytes);
  assert.equal(row.sha256, receipt.sha256);
  assert.equal(digest(content), receipt.sha256);
  verified.push({ path, content, receipt });
}
for (const { path, content, receipt } of verified) {
  await mkdir(dirname(path), { recursive: true });
  let existing = false;
  try {
    await writeFile(path, content, { flag: "wx" });
  } catch (error) {
    if (error.code !== "EEXIST") throw error;
    existing = true;
  }
  assert.equal(digest(await readFile(path)), receipt.sha256, "The shared file has a different owner revision");
  console.log(JSON.stringify({ path, ...receipt, existing }));
}
