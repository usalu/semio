/** 🕸️ Reports source paths from the repository's own provider-closure implementation. */
import assert from "node:assert/strict";
import { resolve, relative } from "node:path";
import { readFileSync } from "node:fs";

const root = process.cwd();
const library = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const graph = resolve(library, "🏗️build/🕸️graph/📥️inference");
const inference = await import(resolve(graph, "🟨️.mjs"));
await inference.libraryBootstrap;
const { createScriptInputCache, relativeScriptInputs } = await import(resolve(graph, "🧭️script-inputs/🟨️.mjs"));
const { observeInferenceSnapshotV1 } = await import(resolve(library, "🏗️build/👁️observation/🟨️.mjs"));
const designation = resolve(library, "🏃️process/🔌️providers/🔣️.json");
const context = { workspaceRoot: root, scriptProviderDesignation: designation, lateClosures: false };
const cache = createScriptInputCache(context);
const provider = resolve(library, "🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts");

const expectClean = process.argv.includes("--expect-clean");
let actualPaths: string[] | undefined;
try {
  const walk = await observeInferenceSnapshotV1(() => relativeScriptInputs([provider], root, cache, true));
  const facts = walk.value ?? walk;
  if (Array.isArray(facts)) actualPaths = facts.filter(path => typeof path === "string");
  const matches = Array.isArray(facts) ? facts.filter(path => typeof path === "string" && /🌓️theme\/(🌈️color|🎛️active-theme)\/🟦️\.ts$/u.test(path)) : Object.keys(facts);
  console.log("Official closure matches", JSON.stringify(matches));
} catch (error) {
  console.log("Closure stopped:", String(error).slice(0, 1000));
}
type WalkNode = { path: string; imports: { path?: string; port?: string }[] };
const nodes: WalkNode[] = [...(cache.walkNodes?.values() ?? [])].map(entry => entry.node).filter(Boolean);
console.log("Closure node shape", Object.keys(nodes.find(node => node.path === provider) ?? nodes[0] ?? {}));
const imports = new Map<string, Set<string>>();
const ports: Record<string, string> = JSON.parse(readFileSync(designation, "utf8")).providers;
for (const node of nodes) {
  const edges = imports.get(node.path) ?? new Set<string>();
  for (const edge of node.imports ?? []) {
    if (edge.path) edges.add(edge.path);
    if (edge.port && ports[edge.port]) edges.add(resolve(library, "🏃️process/🔌️providers", ports[edge.port]));
  }
  imports.set(node.path, edges);
}
const queue = [provider];
const from = new Map<string, string>([[provider,""]]);
for (const path of queue) {
  for (const member of imports.get(path) ?? []) {
    if (from.has(member)) continue;
    from.set(member, path);
    queue.push(member);
  }
}
const rendererSource = (path: string) => /🌓️theme\/(🌈️color|🎛️active-theme)\/🟦️\.ts$/u.test(path) ||
  path.includes("/🕸️NodeGraph/📦️packages/🦀️rust/🟦️.tsx") ||
  (path.includes("/🖼️assets/") && path.includes("/🤖️generated/"));
for (const path of queue.filter(rendererSource)) {
  const chain = [];
  for (let cursor = path; cursor; cursor = from.get(cursor) ?? "") chain.push(relative(root, cursor));
  console.log(chain.reverse().join("\n→ "));
}
console.log("Linked source nodes", imports.size, "reachable", queue.length);

if (expectClean) {
  assert.ok(actualPaths?.length, "The repository did not return a real provider closure.");
  const forbidden = actualPaths.filter(rendererSource);
  assert.deepEqual(forbidden, [], "Artifact-package provider still reaches renderer build outputs.");
}
