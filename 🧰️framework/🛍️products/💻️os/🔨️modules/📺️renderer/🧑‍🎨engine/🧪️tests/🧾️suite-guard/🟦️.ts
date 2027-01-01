/** 🧾️ Law: Every Vitest suite of the renderer and shared UI belongs to a maintained configuration. */
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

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
  const out = execFileSync(process.execPath, [join(repo, "node_modules/vitest/vitest.mjs"), "list", "--filesOnly", "--json", "--config", join(framework, config)], { cwd: repo, env: { ...process.env, SEMIO_TEST_LEVEL: "exhaustive", SEMIO_INCLUDE_AGENT_BRIDGE: "0" }, encoding: "utf8", maxBuffer: 1 << 26, stdio: ["ignore", "pipe", "ignore"] });
  return (JSON.parse(out.slice(out.indexOf("["))) as { file: string }[]).map((row) => realpathSync(row.file));
}));

const testImports = /(?:from|import)\s*\(?\s*["'](\.[^"']+)["']/gu;

function coveredSources(suites: ReadonlySet<string>, sources: ReadonlyMap<string, string>): ReadonlySet<string> {
  const covered = new Set<string>();
  const pending = [...suites];
  while (pending.length > 0) {
    const file = pending.pop()!;
    if (covered.has(file)) continue;
    covered.add(file);
    const source = sources.get(file);
    if (source === undefined) continue;
    for (const match of source.matchAll(testImports)) {
      const imported = resolve(dirname(file), match[1]!);
      if (sources.has(imported) && !covered.has(imported)) pending.push(imported);
    }
  }
  return covered;
}

describe("suite guard", () => {
  it("finds every suite in a configured test target", () => {
    const files = new Map(SCOPES.flatMap((scope) => sources(join(framework, scope))).map((file) => [realpathSync(file), readFileSync(file, "utf8")]));
    const covered = coveredSources(listed(), files);
    const missing = [...files].flatMap(([file, source]) =>
      (file.includes("🧪️tests") || /\.test\.tsx?$/u.test(file)) && !file.includes("🎚️config") && !covered.has(file) && /from ["']vitest["']/u.test(source)
        ? [relative(framework, file)]
        : [],
    );
    expect(missing, "add these suites to a vitest config").toEqual([]);
  }, 600_000);
});
