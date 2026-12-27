/** 🏃️ Runs the Forms journeys against an already served origin: `forms-journeys-run.ts <origin> [playwright test arguments]`.
 * The Playwright CLI is resolved from the suite itself, so the runner and the suite share one `@playwright/test`. */
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

const repository = join(import.meta.dir, "../../../../../../..");
const suite = join(repository, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const fromSuite = createRequire(join(suite, "🟦️.ts"));
const cli = join(dirname(createRequire(fromSuite.resolve("@playwright/test")).resolve("playwright/package.json")), "cli.js");
const [origin, ...rest] = process.argv.slice(2);
if (!origin) throw new Error("usage: forms-journeys-run.ts <origin> [playwright test arguments]");
const browserTests = spawn(process.execPath, [cli, "test", "--config", join(suite, "🎚️config/🟦️.ts"), ...rest], {
  cwd: repository,
  stdio: "inherit",
  env: {
    ...process.env,
    PLAYWRIGHT_BASE_URL: origin,
    PLAYWRIGHT_BROWSERS_PATH: process.env.PLAYWRIGHT_BROWSERS_PATH ?? join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"),
    FORMS_JOURNEY_OUTPUT: process.env.FORMS_JOURNEY_OUTPUT ?? join(import.meta.dir, "🗑️generated/forms-journeys/run"),
  },
});
let cancelled = false;
const cancel = () => { cancelled = true; browserTests.kill("SIGINT"); };
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const code = await new Promise<number>((resolve, reject) => {
    browserTests.once("error", reject);
    browserTests.once("exit", status => resolve(status ?? 1));
  });
  process.exitCode = cancelled ? 130 : code;
} finally {
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
