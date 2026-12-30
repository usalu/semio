/** 🩹 Restores missing glTF sources and fixtures from an authenticated replica without replacing live files. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";

type Row = { path: string; base64: string; bytes: number; sha256: string };
const [peer, input, scope] = process.argv.slice(2);
assert(peer && /^g[0-9]+-m[0-9]+$/.test(peer));
assert(input);
const root = process.cwd();
const initial = JSON.parse(input) as string[];
assert(initial.length && initial.every(path => !isAbsolute(path) && !path.split(/[\\/]/u).includes("..")));
const packageRoot = resolve(root, scope ?? dirname(dirname(initial[0]!)));
const within = (directory: string, path: string): boolean => {
  const child = relative(directory, path);
  return child !== "" && !isAbsolute(child) && child !== ".." && !child.startsWith(".." + sep);
};
assert(within(root, packageRoot));
const withinPackage = (path: string) => within(packageRoot, path);
const wirePath = (path: string) => relative(root, path).split(sep).join("/");
const pending = new Set(initial.map(path => resolve(root, path)));
const inspected = new Set<string>();
const staged = new Map<string, { bytes: Buffer; digest: string }>();

async function fetchRows(paths: readonly string[]): Promise<Map<string, Row>> {
  const request = JSON.stringify({ paths: paths.map(wirePath) });
  const result = Bun.spawn(["repo", "fleet", "mesh", "call", peer!, "read", "--input=" + request], {
    cwd: root, env: { ...process.env, SEMIO_LANGUAGE: "en" }, stdio: ["ignore", "pipe", "pipe"],
    signal: AbortSignal.timeout(20000),
  });
  const [out, , exit] = await Promise.all([new Response(result.stdout).text(), new Response(result.stderr).text(), result.exited]);
  if (exit !== 0) throw Error("The authenticated replica read failed");
  const response = JSON.parse(out.slice(out.indexOf("{"), out.lastIndexOf("}") + 1));
  assert.equal(response.ok, true);
  const rows = new Map<string, Row>((response.result.rows as Row[]).filter(row => typeof row.base64 === "string").map(row => [resolve(root, row.path), row]));
  if (response.result.rest.length) {
    assert(rows.size > 0, "The replica could not return a file within its read limit");
    for (const [path, row] of await fetchRows(paths.filter(path => !rows.has(path)))) rows.set(path, row);
  }
  return rows;
}

while (pending.size) {
  assert(inspected.size + pending.size < 65, "Package repair exceeded its declared scope");
  const current = [...pending].slice(0, 6);
  current.forEach(path => pending.delete(path));
  const missing = (await Promise.all(current.map(async path => !await Bun.file(path).exists() ? path : null))).flatMap(path => path === null ? [] : [path]);
  const rows = missing.length ? await fetchRows(missing) : new Map<string, Row>();
  for (const path of current) {
    assert(withinPackage(path), relative(root, path));
    inspected.add(path);
    const file = Bun.file(path);
    let bytes: Buffer;
    if (await file.exists()) bytes = Buffer.from(await file.arrayBuffer());
    else {
      const row = rows.get(path);
      assert(row, "Missing from the replica: " + relative(root, path));
      bytes = Buffer.from(row.base64, "base64");
      assert.equal(bytes.length, row.bytes);
      assert.equal(new Bun.CryptoHasher("sha256").update(bytes).digest("hex"), row.sha256);
      staged.set(path, { bytes, digest: row.sha256 });
    }
    if (!path.endsWith(".rs")) continue;
    const source = bytes.toString("utf8");
    for (const match of source.matchAll(/#\[path\s*=\s*"([^"]+)"\]|include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)/gu)) {
      const required = resolve(dirname(path), (match[1] ?? match[2])!);
      if (!withinPackage(required)) { assert(await Bun.file(required).exists(), relative(root, required)); continue; }
      if (!inspected.has(required)) pending.add(required);
    }
  }
}

for (const [path, { bytes, digest }] of staged) {
  await mkdir(dirname(path), { recursive: true });
  try {
    await writeFile(path, bytes, { flag: "wx" });
    console.log(JSON.stringify({ restored: relative(root, path), sha256: digest }));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    console.log(JSON.stringify({ alreadyPresent: relative(root, path) }));
  }
}
console.log(JSON.stringify({ restored: staged.size, inspected: inspected.size }));
