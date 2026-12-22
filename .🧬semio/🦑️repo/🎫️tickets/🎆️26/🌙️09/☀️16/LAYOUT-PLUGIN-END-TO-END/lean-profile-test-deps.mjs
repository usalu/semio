import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const require = createRequire(new URL("./🗑️generated/claude-deps2/bootstrap/package.json", import.meta.url));
const TOML = require("@iarna/toml");
const root = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile");
const { renderCargoProfileConfigurationV1 } = await import(pathToFileURL(resolve(root, "🟦️.ts")).href);
const { prototypeLeanStripped, target, producer, operation, owner, lean } = await Bun.file(resolve(root, "🧪️tests/🪶️regular-wasi-lean/🔣️.json")).json();
const cases = prototypeLeanStripped.map(name => {
  const request = {version: 1, mode: "prototype", target, producer, operation, compositions: [name]};
  const {selectors} = renderCargoProfileConfigurationV1(request, owner, "repository");
  const actual = TOML.parse(selectors.join("\n")).profile.prototype;
  return {name, expected: lean.lto, actual: actual.lto, strip: actual.strip};
});
console.log(JSON.stringify(cases));
if (cases.some(row => row.actual !== row.expected || row.strip !== "symbols")) process.exitCode = 1;
