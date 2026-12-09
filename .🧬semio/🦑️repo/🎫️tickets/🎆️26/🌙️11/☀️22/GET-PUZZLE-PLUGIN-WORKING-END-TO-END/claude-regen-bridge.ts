/** 🌉️ Regenerates the component bridge of one verification output into a copy that shares every other file by symlink. */
import { mkdirSync, readFileSync, readdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";

const [source, target] = process.argv.slice(2).map((path) => resolve(path));
const base = "semio_hub_puzzle_component";
mkdirSync(target, { recursive: true });
for (const name of readdirSync(source)) if (name !== "🌉️bridge.js") try { symlinkSync(join(source, name), join(target, name)); } catch (error: any) { if (error.code !== "EEXIST") throw error; }
const document = JSON.parse(readFileSync(join(source, "🔣️.json"), "utf8"));
writeFileSync(join(target, "🌉️bridge.js"), pluginComponentBridgeSource(base, monolithicComponentTable(document, base)));
console.log("Bridge regenerated into", target);
