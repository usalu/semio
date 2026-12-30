import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { browserRuntime } from "./lib-1229.mjs";
const initial = process.env.PLAYWRIGHT_BROWSERS_PATH;
try {
  delete process.env.PLAYWRIGHT_BROWSERS_PATH;
  const runtime = await browserRuntime();
  const env = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts")).href);
  assert.equal(process.env.PLAYWRIGHT_BROWSERS_PATH, env.repoPlaywrightBrowsersPath(process.cwd()));
  const options = runtime.browserLaunchOptionsV1();
  assert.equal(options.headless, true); assert.ok(options.args.some(arg => arg.includes("--max-old-space-size")));
  assert.ok(options.args.includes("--use-angle=swiftshader")); assert.equal(typeof runtime.launchBrowserV1, "function"); assert.equal(typeof runtime.chromium.launchPersistentContext, "function");
  process.env.PLAYWRIGHT_BROWSERS_PATH = "caller-selected"; await browserRuntime(); assert.equal(process.env.PLAYWRIGHT_BROWSERS_PATH, "caller-selected");
  console.log("PASS: repository browser cache and GPU policy with caller override; no browser launched");
} finally { if (initial === undefined) delete process.env.PLAYWRIGHT_BROWSERS_PATH; else process.env.PLAYWRIGHT_BROWSERS_PATH = initial; }
