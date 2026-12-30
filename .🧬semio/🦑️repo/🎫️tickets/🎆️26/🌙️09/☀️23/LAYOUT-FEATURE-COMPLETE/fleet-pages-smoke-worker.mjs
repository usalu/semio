/** 🌍️ Runs the shipped Pages smoke test against its exact local copy. */
import assert from "node:assert/strict";
import { chmod, cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream, mkdirSync, writeFileSync } from "node:fs";
import { pipeline } from "node:stream/promises";
import { Transform } from "node:stream";
import { createGunzip } from "node:zlib";

const [site, report, expected, browserSource, mode] = process.argv.slice(2);
const firefox = mode === "firefox" || mode === "firefox-panel";
const controls = ["controls", "controls-reload", "controls-pages"].includes(mode);
const authoring = mode === "author" || controls;
const reload = mode === "reload" || mode === "reload-preview";
let runtime;
assert.match(expected, /^[0-9a-f]{64}$/u);
process.env.PLAYWRIGHT_BROWSERS_PATH = join(homedir(), "Documents", "semio", ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
process.env.SEMIO_PAGES_CHROMIUM_SHELL = "1";
const receipt = async () => createHash("sha256").update(await readFile(join(site, ".semio-site.json"))).digest("hex");
let result;
const trace = [];
for (const channel of ["log", "error"]) {
  const original = console[channel].bind(console);
  console[channel] = (...args) => {
    trace.push(args.map(String).join(" ").slice(0, 1200));
    if (trace.length > 35) trace.shift();
    original(...args);
  };
}
const deadline = setTimeout(() => {
  mkdirSync(dirname(report), { recursive: true });
  writeFileSync(report, JSON.stringify({ receipt: expected, error: "Remote browser step exceeded its diagnostic deadline", trace }) + "\n", { flag: "wx" });
  process.exit(0);
}, authoring || reload ? 620_000 : 100_000);
deadline.unref();
try {
  if (browserSource) {
    runtime = await mkdtemp(join(tmpdir(), "l-"));
    const revision = join(runtime, firefox ? "firefox-1555" : "chromium_headless_shell-1248");
    await cp(browserSource, revision, { recursive: true, errorOnExist: true, force: false });
    const executable = join(revision, firefox ? "firefox/Nightly.app/Contents/MacOS/XUL" : "chrome-headless-shell-mac-arm64/chrome-headless-shell");
    const packed = executable + ".gz";
    const hash = createHash("sha256");
    const tap = new Transform({ transform(chunk, _encoding, done) { hash.update(chunk); done(null, chunk); } });
    await pipeline(createReadStream(packed), createGunzip(), tap, createWriteStream(executable, { flags: "wx" }));
    assert.equal(hash.digest("hex"), firefox ? "4e99a9ecfd34784fc22e74b451257b9863e2459b1cdb1e8be342704dd2f596d2" : "77d8278b1ac9d0687fad4e817ea83023ede09b1deef36e1864b49ba194ac9634");
    await chmod(executable, 0o700);
    if (firefox) {
      const executables = JSON.parse(await readFile(join(revision, "firefox-executables.json"), "utf8"));
      for (const path of executables) {
        assert.ok(path.startsWith("firefox/") && !path.split("/").includes(".."));
        await chmod(join(revision, path), 0o700);
      }
      const fixtureHome = join(runtime, "profile-home");
      await mkdir(fixtureHome, { recursive: true });
      process.env.HOME = fixtureHome;
      process.env.TMPDIR = fixtureHome;
      process.env.XDG_CACHE_HOME = fixtureHome;
      process.env.XDG_CONFIG_HOME = fixtureHome;
    }
    process.env.PLAYWRIGHT_BROWSERS_PATH = runtime;
    process.env.SEMIO_PAGES_ROUTE_FIXTURE = "1";
    if (["canvas", "owner", "panel", "firefox-panel"].includes(mode)) process.env.SEMIO_PAGES_LAYOUT_CANVAS_BOOT = "1";
    if (["owner", "panel", "firefox-panel"].includes(mode)) process.env.SEMIO_PAGES_LAYOUT_LEASE_WIRING = "1";
    if (mode === "panel" || mode === "firefox-panel") process.env.SEMIO_PAGES_LAYOUT_PANEL_WIRING = "1";
    if (mode === "software") process.env.SEMIO_PAGES_SOFTWARE_CANVAS_CONTROL = "1";
    if (mode === "shell") process.env.SEMIO_PAGES_ATTACH_WITHOUT_CANVAS_PAINT = "1";
  }
  assert.equal(await receipt(), expected);
  process.argv = [process.argv[0], process.argv[1], site, firefox ? "firefox" : "chromium", "--candidate"];
  if (authoring) {
    process.env.SEMIO_PROBE_URL = "http://127.0.0.1:49153/?plugin=layout&example=blank";
    process.env.SEMIO_PROBE_OUTPUT_TICKET = runtime;
    process.env.SEMIO_PROBE_OUT = "author";
    process.env.SEMIO_PROBE_PAGES = site;
    if (expected === "e8a9173486423ca5abf84bf80650f60fd3a32629d7b5e3df5c25b440e2ac4442") {
      process.env.SEMIO_LAYOUT_BLANK_POINTS = "595,842";
    }
    if (controls) process.env.SEMIO_LAYOUT_BLANK_SELECTION_COVERAGE = "1";
    await import("./pages-smoke.bundle.mjs");
    const author = JSON.parse(await readFile(join(runtime, "🗑️generated", "author", "report.json"), "utf8"));
    process.exitCode = 0;
    if (author.complete !== true) {
      const consoleLog = await readFile(join(runtime, "🗑️generated", "author", "console.txt"), "utf8");
      const messages = consoleLog.split("\n").filter(line => /example|boot|failed|refused|error/i.test(line)).slice(-15);
      throw Error(JSON.stringify({ steps: author.steps, failure: author.failure, messages }).slice(0, 12000));
    }
    result = { receipt: expected, chromium: 1248, mode, steps: author.steps };
  } else if (reload) {
    process.env.SEMIO_PROBE_URL = "http://127.0.0.1:49153/?plugin=layout&example=demo";
    process.env.SEMIO_PROBE_PAGES = site;
    process.env.SEMIO_LAYOUT_KEEP_PREVIEW_PAGE = mode === "reload-preview" ? "1" : "0";
    await import("./pages-smoke.bundle.mjs");
    const saved = trace.find(line => line.startsWith("saved "));
    const restored = trace.find(line => line.startsWith("PASS restored "));
    const status = process.exitCode;
    process.exitCode = 0;
    assert.ok(!status && saved && restored, "The browser reload did not restore the authored story and Preview page");
    result = { receipt: expected, mode, saved, restored };
  } else {
    await import("./pages-smoke.bundle.mjs");
    result = { receipt: expected, browser: firefox ? "firefox-1555" : "chromium-1248", transport: browserSource ? "route-fixture" : "http", boot: mode ?? "smoke", desktop: "en", mobile: "de" };
  }
  assert.equal(await receipt(), expected);
} catch (error) {
  result = { receipt: expected, error: String(error.stack ?? error).slice(0, 12000), trace };
} finally {
  clearTimeout(deadline);
  if (runtime) await rm(runtime, { recursive: true, force: true });
}
await mkdir(dirname(report), { recursive: true });
await writeFile(report, JSON.stringify(result) + "\n", { flag: "wx" });
