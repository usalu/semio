/** ⚖️ The start page's reload after an update and the shell's restart after a stopped guest share one record and one limit: whoever comes second
 * shows its message, so the two can never feed each other into a loop. usage (bun, from anywhere): reload-record-law.mjs [site tree, default ~/.sbc/w] */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { JSDOM } from "/Users/ueli/Documents/semio/node_modules/jsdom/lib/api.js";

const tree = process.argv[2] ?? join(homedir(), ".sbc/w");
const { claimAutomaticReloadV1, AUTOMATIC_RELOADS_KEY, RECOVERY_WINDOW_MS } = await import(join(tree, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🟦️.ts"));
const source = readFileSync(join(import.meta.dirname, "publish-site.ts"), "utf8");
const literal = /const RECOVERY = (`<!--recovery-->[\s\S]*?<!--\/recovery-->`);/.exec(source)?.[1];
assert(literal, "publish-site.ts has no recovery script");
const script = /<script>([\s\S]*)<\/script>/.exec(new Function(`return ${literal}`)())[1];

/** A start page of the release whose one of its files fails to load; answers whether it reloaded by itself or showed its message. */
const startPage = async stored => {
  const dom = new JSDOM(`<!doctype html><body><div id="root"></div></body>`, { url: "https://cad.test/", runScripts: "outside-only" });
  const { window } = dom;
  if (stored !== undefined) window.sessionStorage.setItem(AUTOMATIC_RELOADS_KEY, stored);
  let reloading = false;
  window.fetch = () => { reloading = true; return new Promise(() => {}); };
  window.eval(script);
  window.dispatchEvent(new window.Event("vite:preloadError", { cancelable: true }));
  return { reloading, said: !!window.document.getElementById("semio-release"), record: window.sessionStorage.getItem(AUTOMATIC_RELOADS_KEY), storage: window.sessionStorage };
};

const now = Date.now();
const fresh = await startPage();
assert.deepEqual([fresh.reloading, fresh.said], [true, false], "a first failed start reloads by itself");
assert.equal(claimAutomaticReloadV1(fresh.storage, { atMs: now + 1_000, reason: "guest-stop" }), false, "a guest that stops right after the update's reload restarts nothing");
assert.equal(claimAutomaticReloadV1(fresh.storage, { atMs: now + RECOVERY_WINDOW_MS + 1_000, reason: "guest-stop" }), true, "after the window it may");

const after = await startPage(JSON.stringify([{ atMs: now, reason: "guest-stop" }]));
assert.deepEqual([after.reloading, after.said], [false, true], "a file that fails right after the shell's restart shows the message and reloads nothing");

const broken = await startPage(JSON.stringify({ not: "a list" }));
assert.deepEqual([broken.reloading, claimAutomaticReloadV1(broken.storage, { atMs: now, reason: "guest-stop" })], [false, false], "a record that is no list: neither reloads");
console.log("reload record law holds");
