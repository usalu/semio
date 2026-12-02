/** 🎯️ Serves and probes a pinned Draw component inside one admitted capacity envelope. */
import { resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
const [pin, output, mode = "editor"] = process.argv.slice(2);
if (!['editor', 'viewer'].includes(mode)) throw Error("Expected editor or viewer mode");
if (!/^[0-9a-f]{64}$/.test(pin ?? "") || !output) throw Error("Expected exact SHA and fresh output directory");
const ticket = resolve(fileURLToPath(new URL(".", import.meta.url))), generated = join(ticket, "🗑️generated");
const dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts";
const env = { ...process.env, S_OS_PORT: "6064", SEMIO_VITE_HMR: "0", SEMIO_DEV_STALE_COMPONENT_POLICY: "serve", DRAW_NATIVE_BUILD_MODE: "prototype" };
const serve = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "draw-native-dev.ts"), generated, `browser-wd-${mode}-serve`, dev, "serve", "draw", "react", "prototype"], { env, stdout: "inherit", stderr: "inherit" });
let probe; const stop = () => { probe?.kill("SIGTERM"); serve.kill("SIGTERM"); }; process.once("SIGINT", stop); process.once("SIGTERM", stop);
try {
  const origin = "http://127.0.0.1:6064/", url = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), origin);
  const end = Date.now() + 120000;
  for (;;) {
    if (serve.exitCode !== null) throw Error(`serve exited ${serve.exitCode}`);
    try { const response = await fetch(url, { signal: AbortSignal.timeout(2000) }); if (response.ok) { const receipt = await response.json(); if (receipt.wasmSha256 !== pin) throw Error(`served unexpected component ${receipt.wasmSha256}`); break; } } catch (error) { if (String(error).includes("served unexpected component")) throw error; }
    if (Date.now() >= end) throw Error("serve did not become ready in 120 seconds");
    await new Promise(resolve => setTimeout(resolve, 1000));
  }
  console.log("[camera] verified served component", pin, origin);
  probe = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "attest-draw-journeys-26.ts"), `wd-${mode}`, pin, origin, mode], { env, stdout: "inherit", stderr: "inherit" });
  process.exitCode = await probe.exited;
} finally { stop(); await serve.exited; process.off("SIGINT", stop); process.off("SIGTERM", stop); }
