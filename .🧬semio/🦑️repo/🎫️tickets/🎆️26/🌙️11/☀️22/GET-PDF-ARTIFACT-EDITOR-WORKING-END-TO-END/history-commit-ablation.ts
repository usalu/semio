import type { Browser } from "playwright";
import { join } from "node:path";
import { writeFile } from "node:fs/promises";
import { fixture, out, runSteps, session, verdicts } from "./journey-kit.ts";
import { python } from "./command-python.ts";

async function showHistory(page: import("playwright").Page) {
  const { raiseHistory } = await import(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts"));
  await raiseHistory(page);
}

/** 🧪️ Isolates checkpoint custody and the review-to-Finalize handoff on the older staged PDF editor. */
async function check(browser: Browser, tag: string, checkpoint: boolean, waitForPreview: boolean) {
  const pane = await session(browser, "en-US", tag);
  const evidence: Record<string, unknown> = { checkpoint, waitForPreview };
  const band = (id: string) => pane.page.locator(`[data-semio-time-travel] [data-semio-time-travel-control="${id}"]:not([aria-disabled="true"])`);
  try {
    const marker = "Commit Boundary Witness";
    evidence.opened = await pane.open(fixture);
    evidence.inserted = await pane.insertText(marker);
    if (checkpoint) evidence.beforeBytes = (await pane.save(`${tag}-before.pdf`)).bytes.byteLength;
    await showHistory(pane.page);
    const entry = pane.page.locator('[id*="framework.history.entry."]').filter({ hasText: /Insert Text|Set page 0 content/u }).first();
    await entry.locator("button").first().click({ timeout: 20_000 });
    const mutation = pane.page.locator('[id*="framework.history.mutation."]').filter({ hasText: /Set page 0 content/u }).first();
    await mutation.getByRole("button", { name: "Edit", exact: true }).click();
    const index = pane.page.locator('input[id$="framework.history.editor.input.index"]').first();
    evidence.baselineIndex = await index.inputValue({ timeout: 20_000 });
    await index.fill("1");
    await index.press("Tab");
    await band("accept").click({ timeout: 20_000 });
    await band("finalize").waitFor({ state: "visible", timeout: 20_000 });
    if (waitForPreview) await pane.page.waitForTimeout(4000);
    await band("finalize").click();
    await pane.page.locator('[id="ui.dialog.submit"]').click({ timeout: 20_000 });
    const result = await pane.page.waitForFunction(() => {
      const stage = document.querySelector("[data-semio-time-travel]");
      if (!stage) return { state: "inactive" };
      const fault = stage.querySelector("[data-semio-time-travel-fault]")?.getAttribute("data-semio-time-travel-fault");
      return fault ? { state: stage.getAttribute("data-semio-time-travel"), fault, text: stage.textContent } : false;
    }, undefined, { timeout: 60_000 }).then(handle => handle.jsonValue());
    evidence.result = result;
    if (result && result.state !== "inactive") {
      await band("exit").click();
      await pane.page.locator("[data-semio-time-travel]").waitFor({ state: "hidden", timeout: 25_000 });
    }
    const after = await pane.save(`${tag}-after.pdf`);
    const attempted = [0, 1].map(page => {
      const oracle = Bun.spawnSync([...python, join(import.meta.dir, "sweep-views-history-oracle.py"), after.path, `pagehas=${page}:${marker}`, `pagelacks=${1 - page}:${marker}`]);
      return { page, passed: oracle.exitCode === 0, output: oracle.stdout.toString().slice(-500) };
    });
    evidence.saved = { bytes: after.bytes.byteLength, attempted };
    verdicts.push({ step: `${tag}: terminal History state and persisted content observed`, pass: attempted.filter(case_ => case_.passed).length === 1, evidence });
  } finally {
    await writeFile(join(out, `${tag}.json`), JSON.stringify({ ...evidence, faults: pane.faults, notices: await pane.notices() }, null, 1));
    await pane.context.close();
  }
}

/** 📡️ Records the real history cursor offered to the mounted React patch gate without altering its decision. */
async function discardCursor(browser: Browser) {
  const observations: { current: number; incoming: number; upserts: number; stage: string | null }[] = [];
  const observedBrowser = new Proxy(browser, {
    get(target, key, receiver) {
      if (key !== "newContext") return Reflect.get(target, key, receiver);
      return async (options: Parameters<Browser["newContext"]>[0]) => {
        const context = await target.newContext(options);
        context.on("page", page => page.on("console", message => {
          if (message.text().startsWith("discard-cursor-ledger ")) observations.push(JSON.parse(message.text().slice(22)));
        }));
        await context.route(url => /\/💻️os\/🔨️modules\/📺️renderer\/.*\/🛠️ShellHelpers\/🔩️plumbing\/🟦️\.ts$/u.test(decodeURIComponent(url.pathname)), async route => {
          const response = await fetch(route.request().url(), { headers: { "cache-control": "no-cache" } });
          const script = await response.text();
          const gate = /if\s*\(patch\.cursor\s*>\s*currentCursor\)\s*return\s+true;?/u;
          const trace = `console.log("discard-cursor-ledger " + JSON.stringify({current: currentCursor, incoming: patch.cursor, upserts: patch.upserts?.length ?? 0, stage: patch.timeTravel?.stage ?? null}));`;
          if (!response.ok || !gate.test(script)) console.log("History wire probe could not match the served gate", response.status, response.url, script.slice(0, 200));
          await route.fulfill({ status: response.status, contentType: "text/javascript", body: script.replace(gate, clause => trace + clause) });
        });
        return context;
      };
    },
  });
  const pane = await session(observedBrowser, "en-US", "discard-cursor");
  try {
    await pane.setTitle("en", "Original Discard Cursor Title");
    await showHistory(pane.page);
    const row = pane.page.locator(`[id*="framework.history.entry."]`).filter({ hasText: "Set document info" }).first();
    await row.locator("button").first().click();
    const mutation = pane.page.locator(`[id*="framework.history.mutation."]`).filter({ hasText: "Set document info" }).first();
    await mutation.getByRole("button", { name: "Withdraw", exact: true }).click();
    await pane.page.locator(`[id="ui.timeTravel.discard"]`).waitFor({ state: "visible" });
    const cursor = observations.length;
    await pane.page.locator(`[id="ui.timeTravel.discard"]`).click();
    await pane.page.waitForFunction(() => [...document.querySelectorAll<HTMLInputElement>("input")].some(input => input.value === "Original Discard Cursor Title"));
    await pane.page.waitForTimeout(4000);
    const emitted = observations.slice(cursor);
    const seen = emitted.some(offer => offer.incoming === offer.current && offer.upserts === 0 && offer.stage !== "editing");
    verdicts.push({ step: "Discard emits an unchanged-cursor status-only patch", pass: seen, evidence: { cursor, emitted, observations } });
  } finally {
    await writeFile(join(out, "discard-cursor.json"), JSON.stringify(observations, null, 1));
    await pane.context.close();
  }
}

await runSteps(["saved-delayed", "unsaved-fast", "unsaved-delayed"], {
  "discard-cursor": discardCursor,
  "saved-fast": browser => check(browser, "saved-fast", true, false),
  "saved-delayed": browser => check(browser, "saved-delayed", true, true),
  "unsaved-fast": browser => check(browser, "unsaved-fast", false, false),
  "unsaved-delayed": browser => check(browser, "unsaved-delayed", false, true),
});
