import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Script } from "node:vm";

const files = process.argv.slice(2);
const stageDirectory = files[0]?.startsWith("--stage=") ? files.shift().slice("--stage=".length) : undefined;
const fixtureSource = files[0]?.startsWith("--fixture-source=") ? files.shift().slice("--fixture-source=".length) : undefined;
if (files.length === 0 || stageDirectory === "" || fixtureSource === "" || (fixtureSource && !stageDirectory)) {
  throw new Error("Name the scenario files and a staging directory when providing generated fixtures");
}

const fixturePrefix = "🗑️generated/";
const generatedDirectory = fileURLToPath(new URL("./🗑️generated", import.meta.url));
const inputs = new Map();
const fixtures = new Map();
const sha256 = value => createHash("sha256").update(value).digest("hex");
let steps = 0;
for (const file of files) {
  const text = readFileSync(file, "utf8").replace(/\n+$/, "");
  const scenario = JSON.parse(text);
  const scenarioKey = (dirname(resolve(file)) === generatedDirectory ? fixturePrefix : "") + basename(file);
  if (inputs.has(scenarioKey)) throw new Error(`${file}: ambiguous scenario filename`);
  inputs.set(scenarioKey, sha256(text));
  if (!Array.isArray(scenario) || scenario.length === 0) {
    throw new Error(`${file}: expected a nonempty scenario`);
  }
  const names = new Set();
  const saved = new Set();
  for (const [index, step] of scenario.entries()) {
    const location = `${file}:${index + 1}`;
    if (!step || typeof step.name !== "string" || !step.name.trim() || names.has(step.name)) {
      throw new Error(`${location}: expected a unique step name`);
    }
    names.add(step.name);
    const expressions = [["js", step.js]];
    for (const field of ["until", "pointer", "input"]) {
      if (field in step) expressions.push([field, step[field]]);
    }
    if ("files" in step) {
      expressions.push(["files.selectorJs", step.files?.selectorJs]);
      const paths = step.files?.paths;
      if (!Array.isArray(paths) || paths.length === 0 || paths.some(path => typeof path !== "string" || !path.trim())) {
        throw new Error(`${location}: ${step.name} needs upload paths`);
      }
      for (const path of paths) {
        if (path.startsWith("@run/") && !saved.has(path)) {
          throw new Error(`${location}: ${step.name} uses ${path} before its save step`);
        }
        if (stageDirectory && !path.startsWith("@run/")) {
          const name = path.slice(fixturePrefix.length);
          if (!path.startsWith(fixturePrefix) || !/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(name) || name === "receipt.json") {
            throw new Error(`${location}: ${step.name} needs a ticket-relative fixture path`);
          }
          const bytes = readFileSync(fixtureSource ? join(fixtureSource, name) : join(dirname(file), path));
          const previous = fixtures.get(name);
          if (previous && !bytes.equals(previous)) throw new Error(`${location}: conflicting fixture ${path}`);
          fixtures.set(name, bytes);
        }
      }
    }
    if ("save" in step) {
      expressions.push(["save.js", step.save?.js]);
      const path = step.save?.path;
      if (typeof path !== "string" || !path.trim() || saved.has(path)) {
        throw new Error(`${location}: ${step.name} needs a unique save path`);
      }
      saved.add(path);
    }
    for (const [field, expression] of expressions) {
      if (typeof expression !== "string" || !expression.trim()) {
        throw new Error(`${location}: ${step.name} requires a ${field} expression`);
      }
      new Script(`(${expression}\n)`, { filename: `${location} (${step.name} ${field})` });
    }
    for (const field of ["settleMs", "timeoutMs"]) {
      if (field in step && (!Number.isSafeInteger(step[field]) || step[field] < (field === "timeoutMs" ? 1 : 0))) {
        throw new Error(`${location}: ${step.name} has an invalid ${field}`);
      }
    }
    steps += 1;
  }
}
if (stageDirectory) {
  mkdirSync(stageDirectory);
  for (const [name, bytes] of fixtures) writeFileSync(join(stageDirectory, name), bytes, { flag: "wx" });
  const receipt = {
    scenarios: Object.fromEntries(inputs),
    fixtures: Object.fromEntries([...fixtures].map(([name, bytes]) => [name, sha256(bytes)])),
  };
  writeFileSync(join(stageDirectory, "receipt.json"), JSON.stringify(receipt, null, 2) + "\n", { flag: "wx" });
}
console.log(`Validated ${steps} steps in ${files.length} scenarios` + (stageDirectory ? `, staged ${fixtures.size} fixtures` : ""));
