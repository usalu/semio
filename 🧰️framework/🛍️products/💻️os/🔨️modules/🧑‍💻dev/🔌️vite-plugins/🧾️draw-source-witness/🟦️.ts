/** 🧾️ Binds the Draw authored browser modules consumed by Vite to the assets from the same build. */
import { createHash } from "node:crypto";
import { lstat, readFile, readdir, realpath, writeFile } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import type { OwnedBuildPlugin } from "../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { distributionFileWitness, distributionPathOrder } from "../../🚚️distribution/📥️source/🟦️.ts";
import { deriveDrawStartupV1 } from "./🚀️startup/🟦️.ts";
import { hasDrawStartupCssImport } from "./🚀️startup/🎨️css/🟦️.ts";
import block from "./🧱️block.json" with { type: "json" };

export const DRAW_VITE_WITNESS = ".semio-vite-sources.json";
export const DRAW_VITE_WITNESS_INPUTS = [
  "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️.html",
  "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/👆️pointer-lane/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with/📋️clipboard-source.json",
] as const;

export const GLTF_VITE_WITNESS_INPUTS = ["✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🚀️entry/🟦️.ts"] as const;
export const GLTF_VITE_WITNESS_OWNER = "os-dev:stdio-gltf:react";
export const IFC_VITE_WITNESS_INPUTS = ["✏️s/🧑‍💻dev/🎭️variants/🏗️stdio-ifc/🚀️entry/🟦️.ts"] as const;
export const IFC_VITE_WITNESS_OWNER = "os-dev:stdio-ifc-4x3:react";

type Row = { readonly path: string; readonly bytes: number; readonly sha256: string };
type StartupEvidence = Readonly<{ html: string; entry: "index.html" | "🌐️.html"; startup: readonly string[] }>;

export const DRAW_VITE_WITNESS_INPUT_LIMIT = 4096;
export const DRAW_VITE_WITNESS_BYTE_LIMIT = 4_194_304;

export function isDrawViteInputPath(path: string): boolean {
  return !isAbsolute(path) && !/[\\:?\u0000#]/u.test(path)
    && !path.split("/").some(part => !part || part.startsWith(".") || part === "node_modules");
}

/** 🧭️ Recognizes authored code, JSON, stylesheets, and entry HTML coordinates in the workspace source graph. */
export function isDrawViteSourcePath(path: string): boolean {
  return isDrawViteInputPath(path) && /\.(?:[cm]?[jt]sx?|css|html|json)$/u.test(path);
}

/** 🪡️ Tracks the actual bytes Vite consumes from workspace code and raw text modules. */
export function drawSourceWitnessV2(workspace: string, inputs: readonly string[] = DRAW_VITE_WITNESS_INPUTS, owner = "os-dev:draw:react") {
  const root = resolve(workspace), required = new Map<string, Row>();
  const count = owner === "os-dev:draw:react" ? DRAW_VITE_WITNESS_INPUTS.length : owner === block.owner ? block.inputs.length : undefined;
  if ((count === undefined ? (owner !== GLTF_VITE_WITNESS_OWNER && owner !== IFC_VITE_WITNESS_OWNER) || inputs.length === 0 : inputs.length !== count) || new Set(inputs).size !== inputs.length || inputs.some(path => !isDrawViteSourcePath(path))) throw Error("The complete set of repository-relative Pages inputs is required");
  const consumed = new Map<string, Row>(), watched = new Set<string>(), eligible = new Set<string>();
  let startedAt = 0;
  const observe = (path: string) => distributionFileWitness(join(root, path), path);
  const same = (left: Row, right: Row) => left.bytes === right.bytes && left.sha256 === right.sha256;
  const localPath = (id: string) => isAbsolute(id) && !/[?#\u0000]/u.test(id) ? relative(root, id).split(sep).join("/") : "";
  const record = (row: Row) => {
    const expected = required.get(row.path) ?? consumed.get(row.path);
    if (expected && !same(expected, row)) throw Error("Draw Vite input changed: " + row.path);
    if (!consumed.has(row.path) && consumed.size >= DRAW_VITE_WITNESS_INPUT_LIMIT) throw Error("Draw Vite source limit exceeded");
    consumed.set(row.path, row);
  };
  const observeWatchedInput = async (path: string) => {
    const absolute = join(root, path), kind = path.endsWith(".css") ? "stylesheet" : "asset";
    const [before, canonical, canonicalRoot] = await Promise.all([lstat(absolute), realpath(absolute), realpath(root)]);
    if (!isDrawViteInputPath(relative(canonicalRoot, canonical).split(sep).join("/"))) throw Error("Draw Vite input is not a regular workspace file: " + path);
    if (!before.isFile() || Math.floor(before.ctimeMs) > startedAt) throw Error("Draw Vite " + kind + " changed during compilation: " + path);
    const row = await observe(path);
    const after = await lstat(absolute);
    if (!after.isFile() || before.ino !== after.ino || before.dev !== after.dev || before.ctimeMs !== after.ctimeMs || before.size !== row.bytes || after.size !== row.bytes) throw Error("Draw Vite " + kind + " changed during compilation: " + path);
    return row;
  };
  return {
    async start() {
      startedAt = Date.now();
      watched.clear();
      eligible.clear();
      required.clear();
      consumed.clear();
      for (const row of await Promise.all(inputs.map(observe))) required.set(row.path, row);
    },
    async transform(code: string, id: string): Promise<null> {
      const query = id.indexOf("?");
      const raw = query >= 0 && /(?:\?|&)raw(?:&|$)/u.test(id.slice(query));
      const source = raw ? id.slice(0, query) : id;
      const path = localPath(source);
      if (raw ? !isDrawViteInputPath(path) : !isDrawViteSourcePath(path)) return null;
      if (raw) {
        const [file, canonical, canonicalRoot] = await Promise.all([lstat(source), realpath(source), realpath(root)]);
        if (!file.isFile() || !isDrawViteInputPath(relative(canonicalRoot, canonical).split(sep).join("/"))) throw Error("Draw Vite raw source is not a regular workspace file: " + path);
      }
      const bytes = await readFile(source);
      const row = { path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
      const text = bytes.toString("utf8");
      const expected = raw ? `export default ${JSON.stringify(text)}` : text.replace(/^\uFEFF/u, "");
      if (expected !== code.replace(/^\uFEFF/u, "")) throw Error("Draw Vite input changed or was replaced before transformation: " + path);
      record(row);
      eligible.add(path);
      return null;
    },
    async loadAsset(id: string): Promise<null> {
      const query = id.indexOf("?");
      const source = query < 0 ? id : id.slice(0, query);
      const path = localPath(source);
      const url = query >= 0 && /(?:\?|&)url(?:&|$)/u.test(id.slice(query));
      if (!isDrawViteInputPath(path) || (!url && isDrawViteSourcePath(path))) return null;
      if (watched.has(path)) { if (url) eligible.add(path); return null; }
      record(await observeWatchedInput(path));
      if (url) eligible.add(path);
      watched.add(path);
      return null;
    },
    async rememberWatchedStyles(ids: readonly string[]) {
      for (const id of ids) {
        const path = localPath(id);
        if (!isDrawViteInputPath(path) || /[*{}]/u.test(path) || watched.has(path)) continue;
        if ((await lstat(resolve(root, path))).isDirectory()) continue;
        record(await observeWatchedInput(path));
        if (path.endsWith(".css")) eligible.add(path);
        watched.add(path);
      }
    },
    async finish(outDir: string, evidence: StartupEvidence | undefined) {
      if (!evidence || !evidence.startup.length) throw Error("Draw Vite startup evidence missing");
      if (required.size !== inputs.length || inputs.some(path => !eligible.has(path))) throw Error("Draw Vite did not consume every required input");
      const output = resolve(outDir), rows: Row[] = [];
      const visit = async (directory: string, depth: number): Promise<void> => {
        if (depth > 16) throw Error("Draw Vite asset depth exceeded");
        for (const entry of await readdir(directory, { withFileTypes: true })) {
          const absolute = join(directory, entry.name), info = await lstat(absolute);
          if (info.isSymbolicLink()) throw Error("Draw Vite asset is a symlink");
          if (info.isDirectory()) await visit(absolute, depth + 1);
          else if (info.isFile()) {
            if (rows.length >= 2048) throw Error("Draw Vite asset limit exceeded");
            const name = relative(output, absolute).split(sep).join("/");
            rows.push(await distributionFileWitness(absolute, name));
          } else throw Error("Draw Vite asset is not a regular file");
        }
      };
      await visit(join(output, "assets"), 0);
      if (rows.length === 0) throw Error("Draw Vite has no assets");
      const captured = [...consumed.values()].sort((a, b) => distributionPathOrder(a.path, b.path));
      for (const row of captured) if (!same(row, await (watched.has(row.path) ? observeWatchedInput(row.path) : observe(row.path)))) throw Error("Draw Vite input changed: " + row.path);
      rows.sort((a, b) => distributionPathOrder(a.path, b.path));
      const entryFiles = evidence.entry === "index.html" ? [evidence.entry] : [evidence.entry, "index.html", "404.html"];
      for (const name of entryFiles) {
        if (await readFile(join(output, name), "utf8") !== evidence.html) throw Error("Draw Vite HTML changed after startup observation: " + name);
      }
      const names = new Set(rows.map(row => row.path)), startup = [...evidence.startup];
      if (startup.length > 2048 || new Set(startup).size !== startup.length || startup.some((path, index) => !names.has(path) || index > 0 && distributionPathOrder(startup[index - 1]!, path) >= 0)) throw Error("Draw Vite startup asset set invalid");
      for (const path of startup.filter(path => path.endsWith(".css"))) if (hasDrawStartupCssImport(await readFile(join(output, path), "utf8"))) throw Error("Draw Vite startup stylesheet has unresolved imports: " + path);
      const manifest = { version: 2 as const, owner, inputs: captured, outputs: rows, startup };
      const json = JSON.stringify(manifest) + "\n";
      if (Buffer.byteLength(json) > DRAW_VITE_WITNESS_BYTE_LIMIT) throw Error("Draw Vite witness size exceeded");
      await writeFile(join(output, DRAW_VITE_WITNESS), json, { flag: "wx" });
      return manifest;
    },
  };
}

/** 🏗️ Observes ordinary inputs in the main bundle and each separate Vite worker build. */
export function drawSourceWitnessPluginsV2(workspace: string, inputs: readonly string[] = DRAW_VITE_WITNESS_INPUTS, owner = "os-dev:draw:react") {
  const witness = drawSourceWitnessV2(workspace, inputs, owner);
  type WatchFiles = { getWatchFiles(): string[] };
  type Observer = OwnedBuildPlugin & { transform(code: string, id: string): Promise<null>; buildEnd(this: WatchFiles, error?: Error): Promise<void> };
  const observer = (name: string): Observer => ({
    name, enforce: "pre", apply: "build", load: witness.loadAsset, transform: witness.transform,
    async buildEnd(this: WatchFiles, error?: Error) { if (!error) await witness.rememberWatchedStyles(this.getWatchFiles()); },
  });
  let output = "", failed = false, writes = true, evidence: StartupEvidence | undefined, bundle: Parameters<typeof deriveDrawStartupV1>[1] | undefined;
  const main: Observer & { buildStart(): Promise<void> } = {
    ...observer("semio-draw-source-witness"),
    configResolved(config) { output = resolve(config.root, config.build.outDir); writes = config.build.write !== false; },
    async buildStart() { evidence = undefined; bundle = undefined; await witness.start(); },
    transformIndexHtml: { order: "post", handler(html, context) {
      const entry = context.path.replace(/^\//u, "");
      if (entry !== "index.html" && entry !== "🌐️.html") return;
      if (evidence || !context.bundle) throw Error("Draw Vite startup HTML evidence is ambiguous");
      bundle = context.bundle;
      evidence = { html, entry, startup: deriveDrawStartupV1(html, bundle) };
    } },
    async buildEnd(this: WatchFiles, error?: Error) {
      failed = true;
      if (error) return;
      await witness.rememberWatchedStyles(this.getWatchFiles());
      failed = false;
    },
    async closeBundle() {
      if (failed || !writes) return;
      if (!evidence || !bundle || JSON.stringify(deriveDrawStartupV1(evidence.html, bundle)) !== JSON.stringify(evidence.startup)) throw Error("Draw Vite startup graph changed after HTML observation");
      await witness.finish(output, evidence);
    },
  };
  return { main, worker: () => observer("semio-draw-worker-source-witness") };
}

/** 🪪️ Selects the Draw Pages witness for the production browser build. */
export function drawPagesSourceWitnessV2(workspace: string, selection: Readonly<{
  command: string; profile: string; variant: string; renderer: string; staticSite?: string;
}>, inputs?: readonly string[]) {
  const { command, profile, variant, renderer, staticSite } = selection;
  if (command === "build" && profile === "release" && variant === block.variant && renderer === "react" && staticSite === "1") return drawSourceWitnessPluginsV2(workspace, inputs ?? block.inputs, block.owner);
  if (command === "build" && profile === "release" && variant === "stdio-gltf" && renderer === "react" && staticSite === "1") return drawSourceWitnessPluginsV2(workspace, inputs ?? GLTF_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_OWNER);
  if (command === "build" && profile === "release" && variant === "stdio-ifc-4x3" && renderer === "react" && staticSite === "1") return drawSourceWitnessPluginsV2(workspace, inputs ?? IFC_VITE_WITNESS_INPUTS, IFC_VITE_WITNESS_OWNER);
  if (command === "build" && profile === "release" && variant === "draw" && renderer === "react" && staticSite === "1") return drawSourceWitnessPluginsV2(workspace, inputs);
}
