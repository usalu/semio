import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const base = resolve(process.argv[2]!);
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "declaration-owned-tools.json"), "utf8"));
const readJSON = (path: string) => JSON.parse(readFileSync(join(base, path), "utf8"));
const load = (path: string) => import(pathToFileURL(join(base, path)).href);
const { planPythonUnitsV1, planTexUnitsV1, planDotnetUnitsV1, readUnitsPolicyV1, readUnitGraphV1 } = await load("🧩️units/🟦️.ts");
const policy = readUnitsPolicyV1(readJSON("🧩️units/🔣️.json"));
const snapshot = (files: Record<string, string>) => ({files: Object.keys(files).sort(), read: (path: string) => files[path]!});
const python = planPythonUnitsV1(snapshot({"worker.py":"def work() -> int:\n    return 7\n"}), {policy, roots: [""], pins: {}, toolchain: "Python 3.14.4"}).graph;
const tex = planTexUnitsV1(snapshot({"book/main.tex":"\\documentclass{article}\n\\begin{document}\nText\n\\end{document}\n"}), {policy, toolchain: "Tectonic 0.16.9"});
const dotnet = planDotnetUnitsV1(snapshot({"App.csproj":"<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>", "Worker.cs":"public class Worker {}"}), {policy,toolchain:"dotnet 10.0.300"}).graph;
for (const [language, graph] of Object.entries({python, tex, dotnet})) {
  readUnitGraphV1(graph, policy);
  assert.equal(graph.units.length, 1, language);
  assert.deepEqual(graph.units[0].action.argv, fixture.argv[language], language);
}
const cargo = readJSON("⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json").definitions;
assert.equal(cargo.Configuration.const.repoVerb, fixture.repoVerb);
assert.equal(cargo.Policy.properties.repoVerb.const, fixture.repoVerb);
assert.ok(cargo.Policy.required.includes("repoVerb"));
assert.ok(!cargo.Policy.required.includes("command"));
console.log("Production planners preserved Python, TeX and .NET argv; the Cargo policy preserved its Repo verb.");
