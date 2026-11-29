#!/usr/bin/env repo
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { publishedModules, root } from "./guarded-play.ts";

const defaults = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"];
const args = process.argv.slice(2);
const selected = new Set(args.length ? args : defaults);
if (args.length && (selected.size !== args.length || args.some(id => !defaults.includes(id)))) {
  throw Error("Pass one or more distinct Norm plugin IDs");
}

const browser = join(root, ".cache/b/p/m/browser/prototype");
const active = await publishedModules(browser);
const modules = join(browser, "modules");
const staged = readdirSync(modules, { withFileTypes: true }).filter(entry => entry.isDirectory()).flatMap(entry => {
  const directory = join(modules, entry.name);
  try {
    const receipt = JSON.parse(readFileSync(join(directory, "🧾️receipt.json"), "utf8"));
    return [{ directory, pluginId: receipt.pluginId, wasmSha256: receipt.wasmSha256 }];
  } catch {
    return [];
  }
});

for (const pluginId of selected) {
  const candidates = staged.filter(module => module.pluginId === pluginId && active.some(receipt => receipt.pluginId === pluginId && receipt.wasmSha256 === module.wasmSha256));
  if (candidates.length !== 1) {
    console.log(JSON.stringify({ pluginId, activeBrowserModules: candidates.length }));
    process.exitCode = 1;
    continue;
  }
  const [candidate] = candidates;
  const verdict = readComponentSourceVerdictV1(candidate!.directory, root);
  console.log(JSON.stringify({ pluginId, wasmSha256: candidate!.wasmSha256, verdict }));
  if (verdict.kind !== "current") process.exitCode = 1;
}
