/** 🔎️ Checks the worker's installed browser capability without starting the browser. */
import { access, constants, mkdir, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
const relativeCache = ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright";
const file = process.platform === "darwin" ? "chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing" : "chrome-linux64/chrome";
const candidates = [
  ["registered", process.env.PLAYWRIGHT_BROWSERS_PATH],
  ["retained-checkout", process.env.SEMIO_WORKSPACE_ROOT && join(process.env.SEMIO_WORKSPACE_ROOT, relativeCache)],
  ["managed-checkout", join(homedir(), "Documents", "semio", relativeCache)],
  ["playwright-default", join(homedir(), "Library", "Caches", "ms-playwright")],
];
const available = [];
for (const [kind, root] of candidates) {
  if (root) {
    try {
      await access(join(root, "chromium-1248", file), constants.X_OK);
      available.push(kind);
    } catch {}
  }
}
const output = process.argv[2];
await mkdir(dirname(output), { recursive: true });
const body = JSON.stringify({ platform: process.platform, arch: process.arch, browser: 1248, available }) + "\n";
await writeFile(output, body, { flag: "wx" });
process.stdout.write(body);
