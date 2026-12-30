import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
const from = createRequire("/Users/ueli/Documents/semio/🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts");
const cli = join(dirname(createRequire(from.resolve("@playwright/test")).resolve("playwright/package.json")), "cli.js");
const [config, origin, ...rest] = process.argv.slice(2);
process.exit(spawnSync(process.execPath, [cli, "test", "--config", config, ...rest], { cwd: "/Users/ueli/Documents/semio", stdio: "inherit", env: { ...process.env, PLAYWRIGHT_BASE_URL: origin, PLAYWRIGHT_BROWSERS_PATH: join("/Users/ueli/Documents/semio", ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright") } }).status ?? 1);
