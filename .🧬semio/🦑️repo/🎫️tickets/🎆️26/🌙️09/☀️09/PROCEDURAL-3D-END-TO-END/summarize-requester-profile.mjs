/** 📊️ Summarizes requester worker samples and resolves lowered JavaScript import frames. */
import { readFileSync } from "node:fs";
import { basename } from "node:path";

const [component, ...files] = process.argv.slice(2);
const source = readFileSync(component, "utf8");
const imports = new Map([...source.matchAll(/(_trampoline\w+)\.fnName = '([^']+)';/g)].map(([, frame, name]) => [frame, name]));
const addTime = (times, name, micros) => times.set(name, (times.get(name) ?? 0) + micros);
const top = (times) => [...times].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([name, micros]) => [name, Math.round(micros / 1000)]);
for (const file of files) {
  const { profile } = JSON.parse(readFileSync(file, "utf8"));
  const frames = new Map(profile.nodes.map(({ id, callFrame }) => [id, callFrame]));
  if (![...frames.values()].some(({ url }) => url.includes("semio_hub_procedural_component.core.wasm"))) continue;
  const parents = new Map(profile.nodes.flatMap(({ id, children = [] }) => children.map((child) => [child, id])));
  const samples = new Map();
  for (const [index, id] of profile.samples.entries()) addTime(samples, id, profile.timeDeltas[index]);

  let total = 0;
  let idle = 0;
  const self = new Map();
  const inclusiveImports = new Map();
  for (const [id, micros] of samples) {
    const name = frames.get(id).functionName;
    total += micros;
    if (name === "(idle)") idle += micros;
    addTime(self, imports.get(name) ?? name, micros);
    const crossed = new Set();
    for (let parent = id; parent !== undefined; parent = parents.get(parent)) {
      const imported = imports.get(frames.get(parent).functionName);
      if (imported) crossed.add(imported);
    }
    for (const imported of crossed) addTime(inclusiveImports, imported, micros);
  }
  console.log(JSON.stringify({ file: basename(file), totalMs: Math.round(total / 1000), activeMs: Math.round((total - idle) / 1000), selfMs: top(self), inclusiveImportMs: top(inclusiveImports) }));
}
