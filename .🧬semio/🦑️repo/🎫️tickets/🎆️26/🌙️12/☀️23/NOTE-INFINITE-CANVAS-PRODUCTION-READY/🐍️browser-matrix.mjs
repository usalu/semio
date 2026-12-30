/** 🌍️ Checks Note startup, editing and persisted reopen in each installed browser engine. */
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";
import { ready, servedSiteIdentity, settled } from "./🐍️journey-lib.mjs";
import { shell } from "./🐍️journeys-shell.mjs";
import { releaseBrowserMatrixFile, releaseUrl } from "./📦️site-evidence.mjs";
import { documentMatches, matrixStatusProblems, trackBrowserOrigin, trackMatrixPage } from "./📦️browser-matrix-policy.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";

const url = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6082/").href;
const revision = url === releaseUrl ? releaseBrowserRevision() : undefined;
const identity = await servedSiteIdentity(url);
const release = identity?.profile === "release" && url === releaseUrl;
const rows = [];
for (const engine of [chromium, firefox, webkit]) {
  const row = { engine: engine.name(), url, identity, revision, faults: [], checks: [] };
  rows.push(row);
  const testRoot = mkdtempSync(fileURLToPath(new URL("./🗑️generated/matrix-", import.meta.url)));
  const isolatedHome = engine === firefox && process.platform === "darwin" ? join(testRoot, "home") : undefined;
  let context;
  try {
    const options = { locale: "en-US" };
    if (isolatedHome) {
      mkdirSync(isolatedHome);
      options.env = { ...process.env, CFFIXED_USER_HOME: isolatedHome };
    }
    context = await engine.launchPersistentContext(join(testRoot, "profile"), options);
    await context.exposeBinding("__semioMatrixNotice", (_source, notice) => row.faults.push(`notice: ${String(notice).slice(0, 800)}`));
    await context.addInitScript(() => {
      const selector = "[data-semio-window-fault], [data-semio-os-shell-error], [data-semio-transient-notice][role=alert], [data-fault], [data-staged-refusal]";
      const seen = new WeakSet();
      const inspect = (node, descendants) => {
        if (!(node instanceof Element)) return;
        for (const element of [...(node.matches(selector) ? [node] : []), ...(descendants ? node.querySelectorAll(selector) : [])]) {
          if (!seen.has(element) && element.getClientRects().length) {
            seen.add(element);
            window.__semioMatrixNotice(element.textContent?.trim() || "(no text)");
          }
        }
      };
      new MutationObserver((mutations) => { for (const mutation of mutations) { inspect(mutation.target, false); for (const node of mutation.addedNodes) inspect(node, true); } }).observe(document, { subtree: true, childList: true, attributes: true });
    });
    const page = context.pages()[0] ?? await context.newPage();
    row.agent = await page.evaluate(() => navigator.userAgent);
    trackBrowserOrigin(context, url, (kind, detail) => row.faults.push(`${kind}: ${detail}`));
    const track = (target) => trackMatrixPage(target, row.faults);
    track(page);
    context.on("page", track);
    const started = Date.now();
    await page.goto(url, { waitUntil: "domcontentloaded", timeout: 30000 });
    row.capabilities = await page.evaluate(() => ({
      suspending: typeof WebAssembly.Suspending === "function",
      promising: typeof WebAssembly.promising === "function",
    }));
    const outcome = await page.waitForFunction(() => {
      if (document.querySelector("[data-ink-block-id]")) return "editor";
      if (document.querySelector("main[role=alert]")) return "notice";
      if (document.querySelector("[data-semio-os-shell-error], [data-semio-window-fault]")) return "fault";
    }, undefined, { timeout: 30000 });
    row.startup = await outcome.jsonValue();
    row.elapsedMs = Date.now() - started;
    if (row.startup === "editor") {
      let secondTab;
      await shell["persistence-reload"].run(page, {
        check: (name, passed) => row.checks.push({ name, passed }),
        shot: async () => {},
        open: async () => {
          const tab = await context.newPage();
          await tab.goto(url, { waitUntil: "domcontentloaded", timeout: 30000 });
          await ready(tab);
          secondTab = tab;
          return tab;
        },
      });
      const newTab = row.checks.find((check) => check.name === "a new tab opens the same document");
      if (newTab) newTab.passed = newTab.passed && !!secondTab && documentMatches(await settled(page), await settled(secondTab));
    } else {
      row.message = (await page.locator("body").innerText()).slice(0, 360);
    }
  } catch (error) {
    row.startup ??= "fault";
    row.faults.push(String(error.message).slice(0, 800));
  } finally {
    for (const target of context?.pages() ?? []) {
      const notices = await target.locator("[data-semio-window-fault], [data-semio-os-shell-error], [data-semio-transient-notice][role=alert], [data-fault], [data-staged-refusal]").allInnerTexts().catch(() => []);
      for (const notice of notices) row.faults.push(`notice: ${notice || "(no text)"}`);
    }
    await context?.close();
    if (isolatedHome) execFileSync("/bin/chmod", ["-R", "-P", "-N", isolatedHome]);
    rmSync(testRoot, { recursive: true, force: true });
    const current = await servedSiteIdentity(url);
    if (identity && (current?.artifact !== identity.artifact || current.profile !== identity.profile)) {
      row.faults.push("the browser was served more than one build");
    }
    console.log(JSON.stringify(row));
  }
}
if (release && revision !== releaseBrowserRevision()) {
  for (const row of rows) row.faults.push("the browser harness changed during verification");
}
const report = release ? releaseBrowserMatrixFile : "browser-matrix.json";
writeFileSync(new URL(`./🗑️generated/${report}`, import.meta.url), JSON.stringify(rows, null, 2) + "\n");
const problems = matrixStatusProblems(url, identity, rows);
if (problems.length) { console.error(problems.join("\n")); process.exitCode = 1; }
