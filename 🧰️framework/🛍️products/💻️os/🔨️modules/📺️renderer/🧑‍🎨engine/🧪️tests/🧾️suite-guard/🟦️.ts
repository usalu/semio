/** 🧾️ Law: a vitest suite of the renderer and of the UI is run by some config. What is not yet is named in `🔣️unrun.json` with the reason, and that list only shrinks. */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import unrun from "./🔣️unrun.json";

const here = dirname(fileURLToPath(import.meta.url));
const framework = resolve(here, "../../../../../../..");
const repo = resolve(framework, "..");
const SCOPES = ["🛍️products/💻️os/🔨️modules/📺️renderer", "🔨️modules/🖱️ui"];
const CONFIGS = [
  "🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts",
  "🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧪️tests/🎚️config/🟦️.ts",
  "🔨️modules/🖱️ui/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts",
  "🔨️modules/🖼️canvas/🎨️react-renderer/🧪️tests/🎚️config/🟦️.ts",
];

const sources = (folder: string): string[] => readdirSync(folder, { withFileTypes: true }).flatMap((entry) => (entry.name === "node_modules" || entry.name === "dist" ? [] : entry.isDirectory() ? sources(join(folder, entry.name)) : /\.tsx?$/u.test(entry.name) ? [join(folder, entry.name)] : []));
const listed = (): ReadonlySet<string> => new Set(CONFIGS.flatMap((config) => {
  const out = execFileSync(join(repo, "node_modules/.bin/vitest"), ["list", "--filesOnly", "--json", "--config", join(framework, config)], { cwd: repo, env: { ...process.env, SEMIO_TEST_LEVEL: "exhaustive", SEMIO_INCLUDE_AGENT_BRIDGE: "0" }, encoding: "utf8", maxBuffer: 1 << 26, stdio: ["ignore", "pipe", "ignore"] });
  return (JSON.parse(out.slice(out.indexOf("["))) as { file: string }[]).map((row) => realpathSync(row.file));
}));

describe("suite guard", () => {
  it("finds every suite in a config or in the list of the ones that are not run yet, and nothing stale in that list", () => {
    const files = sources(framework);
    const imported = new Set(files.flatMap((file) => [...readFileSync(file, "utf8").matchAll(/(?:from|import)\s*\(?\s*["'](\.[^"']+)["']/gu)].map((match) => resolve(dirname(file), match[1]!))));
    const suites = SCOPES.flatMap((scope) => sources(join(framework, scope))).filter((file) => (file.includes("🧪️tests") || /\.test\.tsx?$/u.test(file)) && !file.includes("🎚️config") && !imported.has(file) && /from ["']vitest["']/u.test(readFileSync(file, "utf8")));
    const run = listed();
    const missing = suites.filter((file) => !run.has(realpathSync(file))).map((file) => relative(framework, file));
    const named = unrun as Readonly<Record<string, string>>;
    expect(missing.filter((file) => !(file in named)), "add these suites to a vitest config").toEqual([]);
    expect(Object.keys(named).filter((file) => !missing.includes(file) && existsSync(join(framework, file))), "these are run now: take them off the list").toEqual([]);
    expect(Object.values(named).every((reason) => reason.length > 0)).toBe(true);
  }, 600_000);
});
