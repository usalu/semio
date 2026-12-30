import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";
import found from "./r50-missing-json-paths.json" with { type: "json" };
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());

const include = [...new Set(found.map(({ importer }) => importer))].filter((path) =>
  !path.includes("🌐️World3dHost") && /["']vitest["']/.test(readFileSync(path, "utf8")),
);
export default defineConfig({ test: { globals: true, environment: "jsdom", include, maxWorkers: 1 } });
