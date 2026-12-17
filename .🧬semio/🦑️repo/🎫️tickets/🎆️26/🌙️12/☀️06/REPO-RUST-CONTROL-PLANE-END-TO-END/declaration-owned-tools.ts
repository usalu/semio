import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { routes } = JSON.parse(readFileSync(join(here, "declaration-owned-tools.json"), "utf8"));
const unitCommand = process.argv[2]!;
const { unitsCommandPortsV1 } = await import(pathToFileURL(resolve(unitCommand)).href);
const toolRegistry = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
const { findToolV1, scanToolCallsV1, toolCallerAllowedV1 } = await import(pathToFileURL(resolve(toolRegistry)).href);
const dotnetUnit = join(dirname(dirname(unitCommand)), "🔷️dotnet", "🟦️.ts");
for (const [tool, path] of [["python", unitCommand], ["dotnet", dotnetUnit], ["tectonic", unitCommand]] as const) {
  const calls = scanToolCallsV1(path, readFileSync(path, "utf8")).filter((call: {tool: string}) => call.tool === tool);
  assert.equal(calls.length, 1, tool);
  assert.ok(toolCallerAllowedV1(findToolV1(tool), path), tool);
}
const signal = new AbortController().signal;
const ports = await unitsCommandPortsV1(process.cwd(), { control: { signal } });
for (const row of routes) {
  const result = await ports.run([row.alias, ...row.arguments], {
    cwd: process.cwd(), signal,
    env: { [row.override]: process.execPath, PATH: join(here, "🗑️generated", "absent-route-path"), SEMIO_TOOL_GUARD: row.guard, SEMIO_LANGUAGE: "en" },
  });
  assert.equal(result.code, 0, row.alias + " " + result.output);
  assert.equal(result.output.trim(), process.versions.bun, row.alias);
}
console.log("Both unit aliases used the explicitly configured registry provider with PATH absent.");
