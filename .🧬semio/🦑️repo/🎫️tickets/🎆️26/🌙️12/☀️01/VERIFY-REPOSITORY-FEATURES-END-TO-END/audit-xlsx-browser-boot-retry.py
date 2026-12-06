"""🧪 Exercise exactly the browser journey startup retry without opening a browser."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
source = (ticket / "xlsx-strict-journey.ts").read_text()
a = source.index("async function bootReplaySession")
b = source.index("\n}\n", a) + 3
c = source.index("  const observedJs = await Promise.all(jsResponses);", b)
d = source.index("  const expectedRefusals:", c)
with TemporaryDirectory(prefix="boot-law-", dir=ticket / "🗑️generated") as directory:
    path = Path(directory) / "law.ts"
    setup = """
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { EventEmitter } from "node:events";
import { dirname, basename } from "node:path";
const replayUrl = new URL("http://localhost:6274/");
const path = "fixture.xlsx";
const core = new URL("semio_hub_stdio_office_component.core.wasm", replayUrl).href;
const bridge = "/🔌️plugin-modules/💼️stdio-office/🌉️bridge.js";
const module = "/🔌️plugin-modules/💼️stdio-office/semio_hub_stdio_office_component.js";
const bytes = Buffer.from("published bridge");
const digest = createHash("sha256").update(bytes).digest("hex");
const browserJs = new Map([[bridge, digest], [module, digest]]);
let outcomes: string[] = [];
let sessions = 0;
let closed = 0;
async function session() {
  const page = new EventEmitter();
  const outcome = outcomes[sessions++];
  return {
    page,
    browser: { close: async () => { closed++; } },
    shot: async () => {},
    boot: async () => {
      if (outcome === "local") page.emit("pageerror", new Error("Failed to fetch dynamically imported module: http://localhost:6274/@fs/renderer.ts?internal=1"));
      if (outcome === "external") page.emit("pageerror", new Error("Failed to fetch dynamically imported module: https://example.com/@fs/renderer.ts"));
      if (outcome !== "ready") throw new Error("boot failure");
      page.emit("response", { url: () => core, status: () => 200, ok: () => true });
      page.emit("response", { url: () => new URL(bridge, replayUrl).href, status: () => 200, body: async () => bytes });
      page.emit("response", { url: () => new URL(module, replayUrl).href, status: () => 503 });
      page.emit("response", { url: () => new URL(bridge, "https://example.com").href, status: () => 200 });
    },
  };
}
"""
    assertions = """
outcomes = ["local", "ready"];
const accepted = await bootReplaySession();
assert.deepEqual([...accepted.coreUrls], [core]);
assert.deepEqual(await Promise.all(accepted.jsResponses), [
  { path: bridge, digest },
  { path: module, error: "HTTP 503" },
]);
await assert.rejects(verifyReplies(accepted.jsResponses), /HTTP 503/);
const delivered = (path: string, value: string) => Promise.resolve({ path, digest: value });
const ok = [delivered(bridge, digest), delivered(module, digest)];
await verifyReplies(ok);
await assert.rejects(verifyReplies([ok[0]]), /Chromium must fetch/);
await assert.rejects(verifyReplies([ok[0], delivered(module, "0".repeat(64))]), /response differs/);
assert.equal(sessions, 2);
assert.equal(closed, 1);
outcomes = ["external", "ready"]; sessions = 0; closed = 0;
await assert.rejects(bootReplaySession(), /boot failure/);
assert.equal(sessions, 1);
assert.equal(closed, 1);
outcomes = ["local", "local", "ready"]; sessions = 0; closed = 0;
await assert.rejects(bootReplaySession(), /boot failure/);
assert.equal(sessions, 2);
assert.equal(closed, 2);
console.log("Passed startup retry, Office response capture and bounded exhaustion.");
"""
    validator = "\nasync function verifyReplies(jsResponses: Awaited<ReturnType<typeof bootReplaySession>>['jsResponses']) {\n" + source[c:d] + "}\n"
    path.write_text(setup + source[a:b] + validator + assertions, encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(path)], check=True)
