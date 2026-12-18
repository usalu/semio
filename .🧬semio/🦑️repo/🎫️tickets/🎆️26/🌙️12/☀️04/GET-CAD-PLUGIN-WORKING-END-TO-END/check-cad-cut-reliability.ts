import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.argv[2] ?? process.cwd();
const repo = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const read = path => readFile(join(repo, path), "utf8");
const entries = await Promise.all([
  read("🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts"),
  read("🏗️build/🏛️sealed/🚪️entry/🟦️.ts"),
  read("🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs"),
  read("⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"),
  read("⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),
]);
const [launch, door, graph, compiler, dependencies] = entries;
console.log(JSON.stringify({ root,
  launchUsesPinRoot: /\{pin,pinned,pinRoot\}/.test(launch),
  sourceDoor: door.split("\n").filter(line => /runCapturedBuildSourceV1|readPartitionPinV1/.test(line)).map(line => line.slice(0, 250)),
  graphKeepsPin: graph.includes("directSnapshotPinEnvironmentV1"),
  compilerProbesMountedRoot: compiler.includes("probeNativeDirectoryCaseSensitivityV1(canonical.root)"),
  dependencyKnowsMutationBoundary: dependencies.includes("beforeMutation"),
}));
