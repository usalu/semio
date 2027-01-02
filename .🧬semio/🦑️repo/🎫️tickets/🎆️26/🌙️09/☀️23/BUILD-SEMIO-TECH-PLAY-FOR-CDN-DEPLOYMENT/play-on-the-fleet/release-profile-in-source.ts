import { readFileSync, realpathSync, renameSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { cargoWorkspaceComputePackagesV1, renderCargoProfileConfigurationV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";

/** 🎚️ Writes the repo's own release profile of wasm components into the workspace manifests of a LAID source folder, because a carried build passes no profile: every value comes from `renderCargoProfileConfigurationV1`, none from here; `trim-paths` needs its feature named on top of a manifest, where it is added when none is named. Replaces the block an earlier run or lto-off-in-source.py wrote; refuses any other release profile, and the checkout. The root workspace stays as it is, except for browser engines: `--browser` takes the profile of the browser packages and every workspace of the plan. Usage: bun release-profile-in-source.ts <laid folder> [--check] [--browser] */
const root = resolve(import.meta.dir, "../../../../../../../.."), folder = resolve(process.argv[2]!), check = process.argv.includes("--check"), browser = process.argv.includes("--browser");
if (`${realpathSync(folder)}/`.startsWith(`${root}/`)) throw Error("this is the checkout, not a laid source");
const plan = (JSON.parse(readFileSync(`${folder}.json`, "utf8")) as { plan: [string, string[]][] }).plan.filter(([workspace]) => browser || workspace !== "."), mark = "# 🎚️ release profile of wasm components, from the repo's profile policy\n", old = '\n[profile.release]\nlto = "off"\n', feature = 'cargo-features = ["trim-paths"]\n\n';
const texts = plan.map(([workspace, crates]) => {
  const path = join(folder, workspace, "Cargo.toml"), held = readFileSync(path, "utf8"), cut = held.includes(mark) ? held.slice(0, held.indexOf(mark)) : held.endsWith(old) ? held.slice(0, -old.length) : held, plain = `${cut.trimEnd()}\n`;
  const named = /^cargo-features\b.*$/mu.exec(plain)?.[0];
  if (named !== undefined && !named.includes('"trim-paths"')) throw Error(`features without trim-paths: ${workspace}`);
  if (/^\s*\[profile\.release\b/mu.test(plain)) throw Error(`a release profile of its own: ${workspace}`);
  const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: "release", target: browser ? "wasm32-unknown-unknown" : "wasm32-wasip2", producer: browser ? "browser-canvas" : "wasm-component", operation: "build", compositions: crates }, workspace === "." ? "Cargo.toml" : `${workspace}/Cargo.toml`, "repository", cargoWorkspaceComputePackagesV1(Bun.TOML.parse(plain)));
  const tables = new Map<string, string[]>();
  for (const selector of rendered.selectors) {
    const at = selector.indexOf("="), key = selector.slice(0, at), dot = key.lastIndexOf("."), table = key.slice(0, dot);
    tables.set(table, [...tables.get(table) ?? [], `${key.slice(dot + 1)} = ${selector.slice(at + 1)}`]);
  }
  const block = [...tables].map(([table, lines]) => `[${table}]\n${lines.join("\n")}\n`).join("\n"), text = `${named === undefined ? feature : ""}${plain}\n${mark}${block}`;
  Bun.TOML.parse(text);
  return { workspace, path, text, block, digest: rendered.digest, held };
});
const kinds = Map.groupBy(texts, row => row.block);
for (const [block, rows] of kinds) console.log(`--- ${rows.length} workspaces, first ${rows[0]!.workspace}\n${block.length > 1800 ? `${block.slice(0, 1800)}… ${block.length} characters` : block}`);
if (!check) for (const { path, text } of texts) { writeFileSync(`${path}.new`, text); renameSync(`${path}.new`, path); }
console.log(check ? "checked" : "written", texts.length, "changed", texts.filter(row => row.held !== row.text).length);
