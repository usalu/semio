/** 🧬 Compares generated-source selection across the Process3D development producers. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspace, draw, ...manifests] = process.argv.slice(2);
if (!workspace || !draw || manifests.length === 0) throw new Error("Provide the workspace, Draw manifest and selected producer manifests");
const root = resolve(workspace);
const library = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const inference = resolve(library, "🏗️build/🕸️graph/📥️inference");
const manifestsModule = await import(pathToFileURL(resolve(inference, "🦀️native-manifests/🟨️.mjs")).href);
const coordinates = await import(pathToFileURL(resolve(inference, "📍️coordinates/🟨️.mjs")).href);
manifestsModule.wire({ coordinates, sourceAnalyses: {}, targetPolicy: {} });
const contracts = JSON.parse(readFileSync(resolve(library, "🔣️taxonomy.json"), "utf8")).generatorContracts;
const { manifestClosureV1 } = await import(pathToFileURL(resolve(library, "⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts")).href);
const cache = new Map(), closures = new Map();
for (const manifest of manifests) {
  const cargo = Bun.TOML.parse(readFileSync(resolve(root, manifest), "utf8")) as { package: { name: string } };
  const directory = dirname(manifest);
  const roots = manifestsModule.nativeDependencyRoots(directory, root, false, cache, closures) as string[];
  const generators = manifestsModule.nativePreparation(directory, root, contracts, false, cache, closures) as { target: string }[];
  const shared = manifestClosureV1(root, [directory], { scope: "package", tests: false });
  const sharedRoots = new Set<string>(shared.crates.map((crate: { directory: string }) => crate.directory));
  const graphRoots = new Set(roots);
  const sharedGenerators = Object.values(contracts as Record<string, { target?: string; nativeConsumers?: string[] }>).filter(contract => contract.nativeConsumers?.some(consumer => sharedRoots.has(consumer))).map(contract => contract.target).sort();
  console.log(JSON.stringify({ package: cargo.package.name, roots: roots.length, sharedRoots: sharedRoots.size, sharedOnly: [...sharedRoots].filter(path => !graphRoots.has(path)).length, graphOnly: roots.filter(path => !sharedRoots.has(path)).length, unsupported: shared.unsupported, sharedGenerators, reachesDraw: roots.includes(dirname(draw)), generators: generators.map(contract => contract.target) }));
}
