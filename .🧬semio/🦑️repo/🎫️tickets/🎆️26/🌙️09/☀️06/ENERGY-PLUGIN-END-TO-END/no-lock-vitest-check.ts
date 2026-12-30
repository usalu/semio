import { resolve, relative } from "node:path";
import { pathToFileURL } from "node:url";
import { mergeConfig } from "vitest/config";

const root = process.cwd();
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const config = await import(pathToFileURL(resolve(root, renderer, "🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts")).href);
const testRoot = resolve(root, renderer, "🎯️targets/⚛️react/📦️packages/🟦️typescript");
const test = resolve(root, renderer, "🧱️elements/📚️DocumentLibrary/🪝️shell/🧪️tests/no-lock-failure.test.tsx");
export default mergeConfig(config.default, { test: { include: [relative(testRoot, test)] } });
