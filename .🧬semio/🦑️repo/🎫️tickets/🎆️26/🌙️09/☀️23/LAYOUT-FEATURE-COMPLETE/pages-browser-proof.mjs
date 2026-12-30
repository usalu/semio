/** 🧪️ Runs cold desktop, mobile and an authoring journey in one browser capacity lease. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [candidate, tag, ...flags] = process.argv.slice(2);
assert.ok(candidate && /^[a-z0-9][a-z0-9-]{0,20}$/u.test(tag ?? "") &&
  flags.length <= 1 && flags.every(flag => flag === "--selection" || flag === "--demo"),
  "Pass the Pages package, a short proof tag, and optionally --selection or --demo");
const example = flags[0] === "--demo" ? "demo" : "blank";
const controller = new AbortController();
const abort = () => controller.abort();
const ticket = dirname(fileURLToPath(import.meta.url));
const run = (script, args, env = process.env) => new Promise((resolve, reject) => {
  const child = spawn("repo", ["tools", "exec", "--light", "--language=en", "bun", "--", script, ...args], {
    cwd: process.cwd(), stdio: "inherit", env, signal: controller.signal,
  });
  child.once("error", reject);
  child.once("close", (code, signal) =>
    code === 0 ? resolve() : reject(new Error(`Browser check ${script} ended with ${signal ?? code}`)));
});
process.once("SIGINT", abort);
process.once("SIGTERM", abort);
try {
  await run(fileURLToPath(new URL("./pages-smoke.mjs", import.meta.url)), [candidate, "chromium", "--candidate"]);
  const host = await serveStaticSite(resolve(candidate));
  try {
    const env = {
      ...process.env,
      SEMIO_PROBE_URL: new URL(`/?plugin=layout&example=${example}`, host.origin).href,
      SEMIO_PROBE_OUT: tag,
      SEMIO_PROBE_OUTPUT_TICKET: ticket,
      SEMIO_LAYOUT_BLANK_SELECTION_COVERAGE: flags[0] === "--selection" ? "1" : "0",
    };
    const receipt = createHash("sha256").update(await readFile(join(candidate, ".semio-site.json"))).digest("hex");
    if (receipt === "e8a9173486423ca5abf84bf80650f60fd3a32629d7b5e3df5c25b440e2ac4442") {
      env.SEMIO_LAYOUT_BLANK_POINTS = "595,842";
    }
    delete env.SEMIO_LAYOUT_POC;
    await run(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-journey.mjs"), [], env);
  } finally {
    host.server.closeAllConnections();
    await new Promise(finish => host.server.close(finish));
  }
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
