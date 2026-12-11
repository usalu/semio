/** 🔌️ Candidate: two real Layout shells reconnect through independently cut Hub relays. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { hubProbeSignIn } from "@semio-tech/framework-os/modules/directory/testkit/client-probe";
import { Wasm32Shell, LIVE_SYNC } from "../../../../../../../🌎️hub/🧪️tests/📺️renderer/🧊️wgpu/🤝️collaboration/🖥️shells/🟦️.ts";
import { prepareDocument } from "../../../../../../../🌎️hub/🧪️tests/📺️renderer/🧊️wgpu/🤝️collaboration/🧭️native-law-and-follow/🟦️.ts";
import { startSeverableRelay } from "../../../../../../../🌎️hub/🧪️tests/📺️renderer/🧊️wgpu/🤝️collaboration/🧲️relay-and-pixels/🟦️.ts";
import { hubCollaborationHumans } from "../../../../../../../🌎️hub/🧪️tests/📺️renderer/🧊️wgpu/🤝️collaboration/📋️contract/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const hub = process.env.SEMIO_LAYOUT_HUB;
const serve = process.env.SEMIO_PROBE_URL;
assert.ok(hub && serve, "SEMIO_LAYOUT_HUB and SEMIO_PROBE_URL are required");
assert.equal(new URL(hub).protocol, "http:", "The severable relay requires a local HTTP Hub");
assert.equal(new URL(serve).searchParams.get("plugin"), "layout");
const humans = hubCollaborationHumans();
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
const deadline = setTimeout(stop, 600_000);
const out = join(ticket, "🗑️generated", "layout-reconnect-candidate");
mkdirSync(out, { recursive: true });
const report = { steps: [], complete: false };
const record = (step, detail) => { report.steps.push({ step, detail }); writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2)); };
const pause = ms => new Promise((resolvePause, reject) => { const timer = setTimeout(resolvePause, ms); controller.signal.addEventListener("abort", () => { clearTimeout(timer); reject(Error("cancelled")); }, { once: true }); });
let browser;
const relays = [];
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  const options = { repoRoot: root, journey: "wasm32", tag: "layout-reconnect", hub, humans, spaceId: null, documentId: null, signal: controller.signal };
  const token = await hubProbeSignIn(hub, humans[0].email, humans[0].password, "layout-reconnect");
  const doc = await prepareDocument(options, "layout.layout", token);
  report.document = { spaceId: doc.spaceId, documentId: doc.documentId };
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
  relays.push(await startSeverableRelay(hub), await startSeverableRelay(hub));
  const started = Date.now();
  const shells = [];
  for (let i = 0; i < 2; i++) shells.push(await Wasm32Shell.boot(browser, humans[i], serve, relays[i].origin, "en", () => Date.now() - started, () => doc.documentId));
  for (const shell of shells) {
    assert.ok((await shell.signIn()).minted, "actual Hub session must be minted");
    const attached = await shell.attach(doc.spaceId, doc.documentId);
    assert.equal(attached.pressed, "activated");
    assert.ok((await shell.waitFor(view => LIVE_SYNC.test(view.sync) && view, 120_000)).value, "actual remote attachment must become live");
  }
  const pages = async shell => (await shell.projection()).filter(node => node.windowId === "framework.panel.artifact" && String(node.key).startsWith("layout-document.page.")).map(node => String(node.key)).sort();
  const prepare = async shell => { if (!(await pages(shell)).length) await shell.activate("framework.panel.artifact", 5_000); };
  for (const shell of shells) await prepare(shell);
  const baseline = await pages(shells[0]);
  assert.ok(baseline.length > 0, "attached Layout artifact pages must be visible");
  assert.deepEqual(await pages(shells[1]), baseline, "both clients start with identical page IDs");
  const addPage = async shell => {
    const selected = await shell.page.locator('[data-semio-wgpu-accessibility] [role=tab][aria-selected=true][data-node-key^="dock.tab."]').evaluateAll(nodes => nodes.map(node => node.getAttribute("data-node-key")).find(key => /blueprint/i.test(key)));
    assert.ok(selected, "active Layout Blueprint required");
    const owner = selected.split(".").slice(3).join(".");
    const segment = [...owner].reduce((state, ch) => /[-_ .]/.test(ch) ? { ...state, upper: true } : !/[A-Za-z0-9]/.test(ch) ? state : !state.text ? { text: ch.toLowerCase(), upper: state.upper } : { text: state.text + (state.upper ? ch.toUpperCase() : ch), upper: false }, { text: "", upper: false }).text;
    await shell.activate(`framework.window.${segment}.engagement.toggle`, 5_000);
    assert.equal(await shell.activate(await shell.awaitKey("action.addPage", 10_000), 5_000), "activated");
    const execute = await shell.keyEndingWith(".action.addPage.execute");
    if (execute) assert.equal(await shell.activate(execute, 5_000), "activated");
  };
  const waitPages = async (shell, predicate) => {
    for (let i = 0; i < 120; i++) { const value = await pages(shell); if (predicate(value)) return value; await pause(500); }
    throw Error("Layout page projection did not converge");
  };
  const beforeCutLines = shells[1].hubLines.length;
  assert.ok(relays[1].sever() > 0, "cut must close real transport sockets");
  await pause(3_000);
  assert.ok(shells[1].hubLines.slice(beforeCutLines).some(line => line.includes("ws-closed") && line.includes("/document/ws")), "document socket must close");
  const heartbeat = await shells[1].beat();
  assert.ok(heartbeat.answered && heartbeat.latencyMs < 2_000, "disconnected renderer remains responsive");
  await addPage(shells[0]);
  const updated = await waitPages(shells[0], ids => ids.length === baseline.length + 1 && baseline.every(id => ids.includes(id)));
  assert.deepEqual(await pages(shells[1]), baseline, "disconnected client retains prior snapshot");
  relays[1].heal();
  assert.ok((await shells[1].waitFor(view => LIVE_SYNC.test(view.sync) && view, 60_000)).value, "client relinks");
  assert.ok(shells[1].hubLines.slice(beforeCutLines).some(line => line.includes("ws-open") && line.includes("/document/ws")), "document socket reopens");
  await waitPages(shells[1], ids => JSON.stringify(ids) === JSON.stringify(updated));
  record("cut-reconnect-convergence", { baseline, updated, heartbeat });
  await addPage(shells[1]);
  const peer = await waitPages(shells[1], ids => ids.length === updated.length + 1 && updated.every(id => ids.includes(id)));
  await waitPages(shells[0], ids => JSON.stringify(ids) === JSON.stringify(peer));
  record("peer-edit", { peer });
  report.complete = true;
} catch (error) {
  report.error = String(error?.stack ?? error);
  process.exitCode = 1;
} finally {
  clearTimeout(deadline);
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
  await browser?.close().catch(() => {});
  for (const relay of relays) await relay.close().catch(() => {});
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
}
