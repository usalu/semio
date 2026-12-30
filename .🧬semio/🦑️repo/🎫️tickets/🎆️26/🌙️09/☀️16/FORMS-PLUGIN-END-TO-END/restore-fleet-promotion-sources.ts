
/** 🧬 Restores the missing generation modules and their authored fixtures from verified replica reads. */
import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import ts from "typescript";

const workspace = process.cwd();
const build = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const receipts = build + "/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts";
const producer = build + "/📸️snapshot/🪪️producer-grant";
const vite = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation";
const owners = [receipts, producer, vite];
const schema = "🧬️schema/🔣️.json";
const entry = "🟦️.ts";
const main = owners.flatMap(dir => [dir + "/" + schema, dir + "/" + entry]);
const fixtures = [receipts + "/🧪️tests/🔣️.json", receipts + "/🧪️tests/🟦️.test.ts"];
const checks = [
  [build + "/📸️snapshot/🪪️flow-grant/🟦️.ts", "7e56683f9f37c46eee2ee05cb573ab4d100e3c245e806c1d5be4db3be867e50a"],
  [build + "/📸️snapshot/🪪️site-grant/🟦️.ts", "031b9036a951a22b347adef97f4e2b265ce65e22fe1f265e97603b49e4d7f485"],
  [build + "/🔧️tools/🐙️semio/🔌️backend/🟦️.ts", "89de51b6c02c55aaca3d85c1857b4a088ae96fae2535528d1b0c2c1aaa0d4f6b"],
] as const;
const pinned = new Map([
  [receipts + "/" + schema, "e71d6dbf3a199cb6a70ae53a4faeac1b7322c1116ffba3fa8dc31f0c89945466"],
  [producer + "/" + schema, "5b42cc11aaa78c8a27fd53f5256d044c881dee88778fe271f15236e1360a7e71"],
  [vite + "/" + schema, "8833da3964845047a284c14031bcaebd0c178340e0c6e4d77b33bbf6c87ad071"],
  [fixtures[0], "2be565b748d754138167a3f1cf48b35f380f89ac50f1754ca35a72b468a30ed0"],
  [fixtures[1], "6d3e20cab5e257159ac27f3a033dee7d942b180d9cbaa8b3a6f268c7ef307069"],
  [receipts + "/" + entry, "a19a8e5da89a266411ce9700b6a3e5003ee5c09cf889678a98917c6936353733"],
  [producer + "/" + entry, "17d159759ea2d97f9b97f1f5cf2af5bc04b1ace9e2f6bbe39d3d406ea3378c8e"],
  [vite + "/" + entry, "6064fbd41539cb5abe47c5456b4dc5695601a84afe8d4201c7c02e64a8f6986b"],
]);

const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const route = resolve(workspace, build, "🚢️fleet-status/⌨️command/🟦️.ts");
const { runFleetCliV1 } = await import(route);

type PeerRow = { path: string; bytes: number; sha256: string; base64: string };

async function read(origin: string, paths: readonly string[]): Promise<Map<string, Buffer>> {
  const output: string[] = [];
  const status = await runFleetCliV1(workspace, ["mesh", "call", origin, "read", "--input=" + JSON.stringify({ paths }), "--json"], process.env, (line: string) => output.push(line));
  const result = JSON.parse(output.join("\n"));
  if (status !== 0 || !result.ok || result.target !== origin || result.result?.rest?.length) throw Error("Incomplete replica read from " + origin);
  const rows = new Map((result.result.rows as PeerRow[]).map(row => {
    if (!paths.includes(row.path) || !row.base64) throw Error("Replica did not return " + row.path);
    const bytes = Buffer.from(row.base64, "base64");
    if (bytes.length !== row.bytes || digest(bytes) !== row.sha256) throw Error("Invalid replica bytes for " + row.path);
    return [row.path, bytes] as const;
  }));
  if (rows.size !== paths.length) throw Error("Replica read omitted a path from " + origin);
  return rows;
}

for (const [path, expected] of checks) {
  const bytes = Buffer.from(await Bun.file(resolve(workspace, path)).arrayBuffer());
  if (digest(bytes) !== expected) throw Error("Caller changed since the custody check: " + path);
}

const supporting = [...main.filter(path => path.endsWith(".json")), producer + "/" + entry, vite + "/" + entry];
const [owner, independent] = await Promise.all([read("g1-m11", main), read("g1-m07", [...supporting, ...fixtures])]);
for (const path of supporting) {
  if (!owner.get(path)?.equals(independent.get(path)!)) throw Error("Replica disagreement for " + path);
}
const files = new Map([...owner, ...fixtures.map(path => [path, independent.get(path)!] as const)]);
for (const [path, expected] of pinned) if (digest(files.get(path)!) !== expected) throw Error("Source changed on the replica: " + path);

const absolutePaths = new Set([...files.keys()].map(path => resolve(workspace, path)));
const scan = new Bun.Transpiler({ loader: "ts" });
for (const [path, bytes] of files) {
  const absolute = resolve(workspace, path);
  if (absolute.length > 256 || path.length > 256) throw Error("Path exceeds 256 characters: " + absolute);
  if (path.endsWith(".json")) {
    JSON.parse(bytes.toString());
  } else {
    const source = ts.createSourceFile(path, bytes.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
    if (source.parseDiagnostics.length) throw Error("Invalid TypeScript: " + path);
    for (const reference of scan.scanImports(bytes.toString())) {
      if (!reference.path.startsWith(".")) continue;
      const dependency = resolve(dirname(absolute), reference.path);
      if (!absolutePaths.has(dependency) && !await Bun.file(dependency).exists()) {
        throw Error("Missing live dependency " + dependency + " from " + path);
      }
    }
  }
  const current = Bun.file(absolute);
  if (await current.exists() && digest(Buffer.from(await current.arrayBuffer())) !== digest(bytes)) {
    throw Error("Local source appeared with different bytes: " + path);
  }
  console.log(JSON.stringify({ path, bytes: bytes.length, sha256: digest(bytes), exists: await current.exists() }));
}

if (process.argv[2] === "--apply") {
  for (const [path, bytes] of files) {
    const absolute = resolve(workspace, path);
    await mkdir(dirname(absolute), { recursive: true });
    try {
      await writeFile(absolute, bytes, { flag: "wx" });
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST" || digest(Buffer.from(await Bun.file(absolute).arrayBuffer())) !== digest(bytes)) throw error;
    }
  }
  for (const [path, bytes] of files) {
    if (digest(Buffer.from(await Bun.file(resolve(workspace, path)).arrayBuffer())) !== digest(bytes)) {
      throw Error("File changed during restoration: " + path);
    }
  }
  console.log("Restored " + files.size + " verified authored files without overwrites.");
}
