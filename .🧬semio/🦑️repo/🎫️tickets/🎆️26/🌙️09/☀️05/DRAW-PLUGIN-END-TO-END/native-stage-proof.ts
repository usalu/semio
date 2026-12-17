import { createHash } from "node:crypto";
import { lstat, open } from "node:fs/promises";
import { spawn } from "node:child_process";
import { isAbsolute, join, resolve } from "node:path";

const root = process.cwd();
const stage = resolve(Bun.argv[2] ?? "");
if (!Bun.argv[2] || Bun.argv[3] !== "--build" || Bun.argv.length !== 4) {
  console.error("Usage: native-stage-proof.ts <stage-directory> --build");
  process.exit(2);
}
const lib = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const { withStageOverlayV1 } = await import(join(lib, "🏗️build/🚉️land/🎭️stage-run/🟦️.ts"));
const { stageCargoSpawnV1 } = await import(join(lib, "🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts"));
const { landChangesetV1 } = await import(join(lib, "🏗️build/🚉️land/🟦️.ts"));
const { nativeRendererCargoArgumentsV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts"));
const cancel = new AbortController();
process.once("SIGINT", () => cancel.abort());
process.once("SIGTERM", () => cancel.abort());
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
async function observe(path: string, maximum: number) {
  const before = await lstat(path, { bigint: true });
  if (!before.isFile() || before.isSymbolicLink() || before.nlink !== 1n || before.size > BigInt(maximum)) throw Error("Bounded regular file required");
  const file = await open(path, "r");
  try {
    const same = (v: typeof before) => v.dev === before.dev && v.ino === before.ino && v.size === before.size && v.mode === before.mode && v.mtimeNs === before.mtimeNs && v.ctimeNs === before.ctimeNs;
    if (!same(await file.stat({ bigint: true }))) throw Error("File changed before opening");
    const hasher = createHash("sha256"), buffer = Buffer.alloc(65536);
    let offset = 0;
    for (;;) {
      cancel.signal.throwIfAborted();
      const { bytesRead } = await file.read(buffer, 0, buffer.length, offset);
      if (!bytesRead) break;
      offset += bytesRead;
      if (offset > maximum) throw Error("File exceeds bound");
      hasher.update(buffer.subarray(0, bytesRead));
    }
    if (BigInt(offset) !== before.size || !same(await file.stat({ bigint: true })) || !same(await lstat(path, { bigint: true }))) throw Error("File changed during observation");
    return { sha256: hasher.digest("hex"), bytes: offset };
  } finally { await file.close(); }
}
await withStageOverlayV1({ root, directory: stage, files: [], language: "en", environment: process.env, signal: cancel.signal, notice: console.error }, {}, async (overlay: string, changeset: any, policy: any) => {
  const entries = changeset.entries.filter((row: any) => row.op === "write");
  if (!entries.length || entries.length > 10000) throw Error("Finite nonempty staged source required");
  const sources: { path: string; sha256: string }[] = [];
  for (const row of entries) {
    const bytes = changeset.bytes.get(row.path);
    if (!bytes || bytes.byteLength > 16777216) throw Error("Bounded staged source required");
    const sha256 = digest(bytes);
    if ((await observe(join(overlay, row.path), 16777216)).sha256 !== sha256) throw Error("Overlay differs from staged source");
    sources.push({ path: row.path, sha256 });
  }
  sources.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const args = ["build", ...nativeRendererCargoArgumentsV1("prototype"), "--message-format=json-render-diagnostics"];
  const start = stageCargoSpawnV1({ root, overlay, arguments: args, store: "isolated", configuration: "prototype", environment: process.env, signal: cancel.signal });
  const child = spawn(start.command, [...start.arguments], { cwd: start.cwd, env: start.environment, stdio: ["ignore", "pipe", "inherit"], signal: cancel.signal, windowsHide: true });
  let pending = "", executable = "", invalid = false;
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", chunk => {
    pending += chunk;
    for (;;) {
      const end = pending.indexOf("\n");
      if (end < 0) break;
      const line = pending.slice(0, end); pending = pending.slice(end + 1);
      if (line.length > 1048576) { invalid = true; child.kill(); return; }
      if (!line.startsWith("{")) continue;
      try {
        const event = JSON.parse(line);
        if (event.reason === "compiler-artifact" && event.target?.name === "semio-wgpu-native" && event.target?.kind?.includes("bin") && typeof event.executable === "string") {
          if (executable && executable !== event.executable) { invalid = true; child.kill(); return; }
          executable = event.executable;
        }
      } catch {}
    }
    if (pending.length > 1048576) { invalid = true; child.kill(); }
  });
  const status = await new Promise<number | null>((accept, reject) => {
    child.once("error", reject);
    child.once("close", accept);
  });
  if (invalid || status !== 0 || !isAbsolute(executable)) throw Error("No successful unique native compiler executable");
  const binary = await observe(executable, 2147483648);
  if (!binary.bytes) throw Error("Empty native executable");
  for (const row of sources) {
    if ((await observe(join(overlay, row.path), 16777216)).sha256 !== row.sha256 || (await observe(join(stage, "tree", row.path), 16777216)).sha256 !== row.sha256) throw Error("Staged source changed during compilation");
  }
  const end = landChangesetV1(stage, policy);
  const describe = (set: any) => set.entries.map((row: any) => ({ path: row.path, op: row.op, sha256: row.op === "write" ? digest(set.bytes.get(row.path)) : null })).sort((a: any, b: any) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  if (JSON.stringify(describe(end)) !== JSON.stringify(describe(changeset))) throw Error("Stage changeset changed during compilation");
  console.log(JSON.stringify({ version: 1, scope: "stage-cargo-executable-only", stage, overlay, sources, executable, binary, mounted: false }));
});
