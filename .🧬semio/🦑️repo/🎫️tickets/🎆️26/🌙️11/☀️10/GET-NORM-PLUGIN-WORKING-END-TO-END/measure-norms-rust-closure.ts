import { open } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const root = process.cwd();
const source = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const cfg = ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_family=wasm", "target_pointer_width=32"];
const arguments_ = process.argv.slice(2), scanTree = arguments_[0] === "--cargo-tree";
const sourceCache = source.createRustSourceAnalysisV1(524_288);
const readSource = async (file: string): Promise<Uint8Array | null> => {
  const descriptor = await open(file, "r").catch(error => {
    if (error.code === "ENOENT") return null;
    throw error;
  });
  if (!descriptor) return null;
  try {
    const stat = await descriptor.stat();
    if (stat.size > source.rustEmbeddedCeilingV1.bytes) throw Error(`File exceeds the probe read ceiling: ${relative(root, file)}`);
    const data = Buffer.allocUnsafe(stat.size);
    const { bytesRead } = await descriptor.read(data, { offset: 0, length: data.length, position: 0 });
    if (bytesRead !== stat.size) throw Error(`File changed during the probe: ${relative(root, file)}`);
    return data;
  } finally { await descriptor.close(); }
};

const manifests = scanTree
  ? [...new Set((await Bun.file(arguments_[1]!).text()).split("\n")
    .map(line => /\(([^()]*)\)(?:\s*\(\*\))?\s*$/u.exec(line)?.[1])
    .filter((directory): directory is string => directory?.startsWith(root + "/") ?? false)
    .map(directory => join(directory, "Cargo.toml")))]
  : arguments_;

for (const path of manifests) {
  const manifest = resolve(path);
  const manifestDirectory = dirname(manifest);
  let name = relative(root, manifest);
  try {
    const definition = Bun.TOML.parse(await Bun.file(manifest).text()) as { lib?: { path?: string }; package: { name: string; build?: string }; features?: Record<string, unknown> };
    name = definition.package.name;
    const entry = resolve(manifestDirectory, definition.lib?.path ?? "src/lib.rs");
    if (scanTree && !definition.lib && !await Bun.file(entry).exists()) continue;
    const generatedInputs = new Set<string>();
    const inputs = await source.readRustSourceClosureV1([entry], root, cfg, readSource, {
      manifestDirectory,
      generated: () => undefined,
      ...(typeof definition.package.build === "string" ? { compilerGenerated: (file: string) => generatedInputs.add(file) } : {}),
    }, sourceCache);
    const counts = source.rustSourceCountsV1(inputs), declaredFeatures = Object.keys(definition.features ?? {});
    const files = scanTree ? undefined : inputs.filter((each: { kind: string }) => each.kind === "source")
      .map((each: { path: string; bytes: number; activeLines: number }) => ({ path: each.path, bytes: each.bytes, lines: each.activeLines }));
    console.log(JSON.stringify({ package: name, manifest: relative(root, manifest), ...counts, declaredFeatures, generatedInputs: [...generatedInputs], ...(files === undefined ? {} : { sourceFiles: files }) }));
  } catch (error) {
    if (!scanTree) throw error;
    console.log(JSON.stringify({ package: name, manifest: relative(root, manifest), error: String(error) }));
  }
}
