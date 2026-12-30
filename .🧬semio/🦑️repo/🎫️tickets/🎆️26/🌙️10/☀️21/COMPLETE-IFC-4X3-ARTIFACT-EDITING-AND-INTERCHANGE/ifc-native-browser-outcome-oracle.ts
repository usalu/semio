/** 🧾 Exercises the IFC outcome check with the installed Playwright JSON reporter. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import plan from "./ifc-native-browser-outcome-cases.json";
import { requireIfcBrowserOutcome } from "./ifc-native-browser-outcome.ts";

const anchor = resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts");
const npm = createRequire(anchor);
const cli = npm.resolve("@playwright/test/cli");
const generated = join(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "ifc-outcome-"));
const config = join(folder, "config.cjs");
const spec = join(folder, "gate.spec.cjs");
const reporter = join(folder, "playwright.json");
await writeFile(config, 'module.exports = { workers: 1, reporter: [["json"]], projects: [{ name: "chromium" }] };');
for (const skipLast of [false, true]) {
  const cases = plan.titles.map((title, index) => {
    const method = skipLast && index === plan.titles.length - 1 ? "test.skip" : "test";
    return method + "(" + JSON.stringify(title) + ", () => expect(true).toBe(true));";
  });
  const testPackage = JSON.stringify(npm.resolve("@playwright/test"));
  await writeFile(spec, "const { test, expect } = require(" + testPackage + ");\n" + cases.join("\n") + "\n");
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", cli, "test", "--config", config], {
    env: { ...process.env, PLAYWRIGHT_JSON_OUTPUT_FILE: reporter }, stdout: "inherit", stderr: "inherit",
  });
  assert.equal(await child.exited, 0);
  const report: unknown = JSON.parse(await readFile(reporter, "utf8"));
  if (skipLast) assert.throws(() => requireIfcBrowserOutcome(report, plan.titles));
  else assert.equal(requireIfcBrowserOutcome(report, plan.titles), plan.titles.length);
}
console.log("Playwright reporter verified a complete suite and a zero-exit suite with a skipped case.");
