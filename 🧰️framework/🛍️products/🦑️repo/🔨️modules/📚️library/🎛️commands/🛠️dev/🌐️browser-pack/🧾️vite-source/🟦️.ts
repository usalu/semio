/** 🧾️ Refuses a Draw release whose private Vite witness differs from its source or assets. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { DRAW_VITE_WITNESS, DRAW_VITE_WITNESS_BYTE_LIMIT, DRAW_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_OWNER, IFC_VITE_WITNESS_INPUTS, IFC_VITE_WITNESS_OWNER, isDrawViteSourcePath } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";
import type { Release } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";
import schema from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🔣️.schema.json" with { type: "json" };

type Row = { readonly path: string; readonly bytes: number; readonly sha256: string };
type DrawViteSourceEvidenceV2 = { readonly sha256: string; readonly startup: readonly Row[] };
const order = (a: string, b: string) => Buffer.from(a).compare(Buffer.from(b));

async function verifyFile(path: string, expected: Row, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const before = await lstat(path);
  if (!before.isFile() || before.isSymbolicLink() || before.size !== expected.bytes) throw Error("Draw Vite witness file changed: " + expected.path);
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(path, { signal })) { bytes += chunk.length; hash.update(chunk); }
  signal?.throwIfAborted();
  const after = await lstat(path);
  if (!after.isFile() || after.isSymbolicLink() || before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || bytes !== expected.bytes || hash.digest("hex") !== expected.sha256) throw Error("Draw Vite witness file changed: " + expected.path);
}

/** 🔍️ Checks the recorded authored graph and exact held Vite asset bytes. */
export async function verifyDrawViteSourcesV2(workspace: string, viteOutput: string, signal?: AbortSignal, variant: "draw" | "stdio-gltf" | "stdio-ifc-4x3" = "draw"): Promise<DrawViteSourceEvidenceV2> {
  const owner = variant === "draw" ? "os-dev:draw:react" : variant === "stdio-gltf" ? GLTF_VITE_WITNESS_OWNER : IFC_VITE_WITNESS_OWNER;
  const required = variant === "draw" ? DRAW_VITE_WITNESS_INPUTS : variant === "stdio-gltf" ? GLTF_VITE_WITNESS_INPUTS : IFC_VITE_WITNESS_INPUTS;
  signal?.throwIfAborted();
  const root = resolve(workspace), output = resolve(viteOutput), manifest = join(output, DRAW_VITE_WITNESS);
  const info = await lstat(manifest).catch(() => { throw Error("Draw Vite witness is missing or unreadable"); });
  if (!info.isFile() || info.isSymbolicLink() || info.size > DRAW_VITE_WITNESS_BYTE_LIMIT) throw Error("Draw Vite witness is missing or invalid");
  const raw = await readFile(manifest, { signal });
  const value: unknown = JSON.parse(raw.toString("utf8"));
  const ownerSchema = { ...schema, properties: { ...schema.properties, owner: { const: owner }, inputs: { ...schema.properties.inputs, minItems: required.length } } };
  if (validateJsonSchemaSubset(ownerSchema, value).length) throw Error("Draw Vite witness schema is invalid");
  const { inputs, outputs, startup } = value as { inputs: Row[]; outputs: Row[]; startup: string[] };
  const assets = new Map(outputs.map(row => [row.path, row]));
  if (!startup.length || startup.some((path, i) => !assets.has(path) || (i > 0 && order(startup[i - 1]!, path) >= 0))) throw Error("Draw Vite witness startup set is invalid");
  const paths = inputs.map(row => row.path);
  if (paths.some((path, i) => !isDrawViteSourcePath(path) || (i > 0 && order(paths[i - 1]!, path) >= 0))) throw Error("Draw Vite witness source set is invalid");
  const present = new Set(paths);
  if (required.some(path => !present.has(path))) throw Error("Draw Vite witness is missing a required source");
  const physicalRoot = await realpath(root);
  for (const row of inputs) {
    signal?.throwIfAborted();
    const path = join(root, row.path), physical = await realpath(path), local = relative(physicalRoot, physical);
    if (!local || isAbsolute(local) || local === ".." || local.startsWith(".." + sep)) throw Error("Draw Vite source escapes workspace");
    await verifyFile(path, row, signal);
  }
  const found: string[] = [];
  const visit = async (directory: string, depth: number): Promise<void> => {
    signal?.throwIfAborted();
    if (depth > 16) throw Error("Draw Vite asset depth exceeded");
    const parent = await lstat(directory);
    if (!parent.isDirectory() || parent.isSymbolicLink()) throw Error("Draw Vite asset directory is invalid");
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      signal?.throwIfAborted();
      const path = join(directory, entry.name), stat = await lstat(path);
      if (stat.isSymbolicLink()) throw Error("Draw Vite asset is a symlink");
      if (stat.isDirectory()) await visit(path, depth + 1);
      else if (stat.isFile()) {
        if (found.length >= 2048) throw Error("Draw Vite asset limit exceeded");
        found.push(relative(output, path).split(sep).join("/"));
      } else throw Error("Draw Vite asset is not a regular file");
    }
  };
  await visit(join(output, "assets"), 0);
  found.sort(order);
  if (JSON.stringify(outputs.map(row => row.path)) !== JSON.stringify(found)) throw Error("Draw Vite witness asset set is invalid");
  for (const row of outputs) await verifyFile(join(output, row.path), row, signal);
  return { sha256: createHash("sha256").update(raw).digest("hex"), startup: startup.map(path => assets.get(path)!) };
}

/** 🚦️ Keeps every verified initial Vite file in the release's startup download. */
export function verifyDrawViteStartupV2(release: Pick<Release, "entry" | "files">, before: DrawViteSourceEvidenceV2, after: DrawViteSourceEvidenceV2): void {
  if (before.sha256 !== after.sha256) throw Error("Draw Vite witness changed during staging");
  if (!before.startup.some(row => row.path === release.entry)) throw Error("Draw Vite witness is missing the staged entry");
  const files = new Map(release.files.map(file => [file.path, file]));
  for (const row of before.startup) {
    const file = files.get(row.path);
    if (!file?.start || file.bytes !== row.bytes || file.sha256 !== row.sha256) throw Error("Draw Vite startup file differs from its witness: " + row.path);
  }
}
