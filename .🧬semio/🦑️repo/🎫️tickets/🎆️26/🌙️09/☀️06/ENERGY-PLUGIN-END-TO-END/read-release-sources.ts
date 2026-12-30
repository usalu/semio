import { createHash } from "node:crypto";
import { link, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

type MeshFile = { path: string; bytes: number; sha256: string; base64: string; mtimeMs: number };
type MeshRefusal = { path: string; error: string };

const ticket = import.meta.dir;
const xlsx = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const table = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table";
const wgpu = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
const stageRun = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run";
const rendererEngine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const renderer = `${rendererEngine}/🧱️elements`;
const ui = "🧰️framework/🔨️modules/🖱️ui";
const shellFileDrop = `${renderer}/🏛️ShellHost/🛬️natural-file-drop`;
const args = Bun.argv.slice(2);
const selected = ([["--xlsx-source=", xlsx], ["--wgpu-source=", wgpu], ["--stage-run-source=", stageRun], ["--file-drop-source=", shellFileDrop], ["--renderer-source=", renderer], ["--renderer-engine-source=", rendererEngine], ["--ui-source=", ui]] as const).flatMap(([prefix, root]) => args.filter(arg => arg.startsWith(prefix)).map(arg => {
  const path = arg.slice(prefix.length);
  if (path.includes("\\") || path.split("/").some(component => !component || component === "." || component === "..")) throw new Error("Invalid module path");
  return `${root}/${path}`;
}));
const recorded = (await Bun.file(join(ticket, "wasi-module-preflight.md")).text())
  .split("\n")
  .filter(line => line.startsWith("- 👁️viewer/") || line.startsWith("- 🧬️schema/"))
  .map(line => line.slice(2));
const paths = selected.length
  ? selected
  : [...recorded.map(path => `${xlsx}/${path}`), `${table}/frozen-axis.rs`, `${table}/frozen-axis-test.rs`];
const restore = args.includes("--restore");
const expected = args.find(arg => arg.startsWith("--expected-sha256="))?.slice("--expected-sha256=".length);
if (expected !== undefined && (!restore || paths.length !== 1 || !/^[0-9a-f]{64}$/u.test(expected))) throw new Error("An exact digest must identify one requested source restoration");

const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const meshReads = await Promise.all(args.filter(arg => !arg.startsWith("--")).map(async worker => {
  const command = Bun.spawn(["repo", "fleet", "mesh", "call", worker, "read", "--input", JSON.stringify({ paths })], {
    stdout: "pipe", stderr: "ignore", env: { ...process.env, SEMIO_LANGUAGE: "en" },
  });
  const [output, status] = await Promise.all([new Response(command.stdout).text(), command.exited]);
  const rows: MeshFile[] = [];
  const refusals: MeshRefusal[] = [];
  try {
    const reply = JSON.parse(output.slice(output.indexOf("{"), output.lastIndexOf("}") + 1));
    if (status !== 0 || reply.ok !== true) throw new Error("read refused");
    for (const row of reply.result.rows as (MeshFile | MeshRefusal)[]) {
      if (!paths.includes(row.path)) throw new Error("unexpected file path");
      if ("error" in row) {
        refusals.push(row);
        continue;
      }
      const bytes = Buffer.from(row.base64, "base64");
      if (bytes.length !== row.bytes || digest(bytes) !== row.sha256) throw new Error("file receipt mismatch");
      rows.push(row);
    }
    return { worker, rows, refusals, available: true };
  } catch (error) {
    return { worker, rows: [], refusals: [], available: false, status, failure: error instanceof SyntaxError ? "reply was not JSON" : (error as Error).message };
  }
}));

const generated = join(ticket, "🗑️generated");
if (restore) await mkdir(generated, { recursive: true });
for (const path of paths) {
  const candidates = meshReads.flatMap(({ worker, rows }) => rows.filter(row => row.path === path).map(row => ({ worker, row })));
  const first = candidates[0]?.row;
  let restored = false;
  if (expected !== undefined && (first?.sha256 !== expected || candidates.some(({ row }) => row.sha256 !== expected))) throw new Error(`Authenticated source differs from the verified digest for ${path}`);
  if (restore && (candidates.length > 1 || expected !== undefined) && first && candidates.every(({ row }) => row.sha256 === first.sha256) && !await Bun.file(path).exists()) {
    const scratch = await mkdtemp(join(generated, "mesh-source-"));
    const bytesPath = join(scratch, "source");
    try {
      await writeFile(bytesPath, Buffer.from(first.base64, "base64"), { flag: "wx" });
      await mkdir(dirname(path), { recursive: true });
      await link(bytesPath, path);
      restored = true;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    } finally {
      await rm(scratch, { recursive: true });
    }
  }
  const local = await Bun.file(path).exists() ? digest(await readFile(path)) : null;
  if (restored && local !== first?.sha256) throw new Error(`Restored bytes changed during the read of ${path}`);
  console.log(JSON.stringify({ path, local, restored, candidates: candidates.map(({ worker, row }) => ({ worker, bytes: row.bytes, sha256: row.sha256, mtimeMs: row.mtimeMs })) }));
}
console.log(JSON.stringify({ peers: meshReads.map(({ worker, available, rows, refusals, status, failure }) => ({ worker, available, files: rows.length, missing: refusals.filter(row => row.error === "missing").length, otherRefusals: refusals.filter(row => row.error !== "missing"), status, failure })) }));
