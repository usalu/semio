/** 🔎️ Replays the captured backup through the real import menu and journey verifier. */
import { openSession, runJourney, steps } from "./📜️journey.mjs";
import { secondaryFailureEvidence } from "./📜️secondary-evidence.mjs";
import { archive, assert, expected, expectedCore, verifyArchive } from "./📦️captured-reconstruction.mjs";

const diagnosticIndex = process.argv.indexOf("--diagnostic-ms");
const horizonMs = diagnosticIndex === -1 ? 600000 : Number(process.argv[diagnosticIndex + 1]);
assert(Number.isSafeInteger(horizonMs) && horizonMs >= 30000 && horizonMs <= 600000, "diagnostic horizon must be between 30 and 600 seconds");
const identity = await verifyArchive();
if (process.argv.includes("--check")) {
  console.log(JSON.stringify({ archive: identity, expectedCore, expected }));
} else {
  assert(process.argv.includes("--url") && process.argv.includes("--published") && process.argv.includes("--out") && process.argv.includes("--packed"), "supply --url, --published, --out and --packed");
  assert(process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256 === expectedCore, "expected core SHA must identify the original candidate");
  const cancelling = process.argv.includes("--cancel-after-work");
  const step = cancelling ? "captured-backup-cancel" : "captured-backup";
  steps.push({
    id: step,
    title: cancelling ? "Cancel the captured backup after visible replay work" : "Import the exact captured backup into a fresh page and verify its complete results",
    async run(state) {
      const session = state.session = await openSession(state.browser);
      const { page } = session;
      const events = [], native = [];
      page.on("console", message => {
        const line = message.text();
        if (/SEMIO_ARCHIVE_DIAG|document load stalled|document load refused|document load watchdog/i.test(line) && native.length < 240) {
          native.push({ seconds: session.now(), type: message.type(), line: line.slice(0, 4000) });
        }
      });
      const record = (kind, detail) => { if (events.length < 512) events.push({ seconds: session.now(), kind, detail: String(detail).slice(0, 1000) }); };
      const browserCdp = await state.browser.newBrowserCDPSession();
      const pageCdp = await page.context().newCDPSession(page);
      await browserCdp.send("Target.setDiscoverTargets", { discover: true });
      browserCdp.on("Target.targetCrashed", e => record("target-crashed", `${e.targetId} ${e.status} ${e.errorCode}`));
      browserCdp.on("Target.targetDestroyed", e => record("target-destroyed", e.targetId));
      browserCdp.on("Target.targetCreated", e => { if (e.targetInfo.type.includes("worker")) record("worker-created", e.targetInfo.type); });
      await pageCdp.send("Runtime.enable");
      pageCdp.on("Runtime.exceptionThrown", e => record("runtime-exception", `${e.exceptionDetails.text} ${e.exceptionDetails.exception?.description ?? ""}`));
      const observeWorker = worker => {
        record("worker", worker.url());
        void worker.evaluate(() => {
          addEventListener("error", event => console.error("backup-probe worker error", event.message));
          addEventListener("unhandledrejection", event => console.error("backup-probe worker rejection", String(event.reason)));
        }).catch(error => record("worker-observer-unavailable", error));
      };
      page.on("worker", observeWorker);
      for (const worker of page.workers()) observeWorker(worker);
      await page.evaluate(() => {
        const samples = window.__backupProbeSamples = [];
        const sample = () => {
          if (samples.length >= 640) return;
          const body = document.body?.innerText ?? "";
          samples.push({ at: performance.now(), progress: document.querySelectorAll("progress,[role=progressbar]").length, recovery: body.includes("Plugin Recovery"), notices: [...document.querySelectorAll('[data-semio-transient-notice][role="alert"]')].map(n => `${n.getAttribute("data-notice-code") ?? ""} ${n.textContent}`.trim()).slice(0, 8), measures: performance.getEntriesByType("measure").filter(e => e.name.startsWith("semio.document.archive.transfer")).slice(-20).map(e => ({ name: e.name, duration: e.duration, detail: e.detail })) });
        };
        window.__backupProbeTimer = setInterval(sample, 1000);
        sample();
        const notices = window.__backupRefusals = [];
        new MutationObserver(() => document.querySelectorAll('[data-semio-transient-notice][role="alert"]').forEach(n => { const text = `${n.getAttribute("data-notice-code") ?? ""} ${n.textContent}`.trim(); if (!notices.includes(text)) notices.push(text); })).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true });
      });
      const noRefusal = async () => { const values = await page.evaluate(() => window.__backupRefusals); assert(values.length === 0, `the shell refused: ${values.join(" | ").slice(0, 600)}`); };
      const results = async () => {
        await session.show("remodeling.results");
        const text = await session.idle({ quiet: 3, timeout: 120 });
        const at = text.search(/RESULTS|ERGEBNISSE/);
        assert(at >= 0, `no Results section: ${text.slice(0, 400)}`);
        return text.slice(at, text.indexOf("Projection", at) > at ? text.indexOf(" Projection", at) : at + 500);
      };
      try {
        const empty = await results();
        assert(empty !== expected, "the fresh page already has the expected results");
        const open = '[data-slot="panel-tab-button"][aria-selected="true"], [data-slot="panel-tab-button"][aria-pressed="true"]';
        for (let turn = 0; turn < 8 && await page.locator(open).count(); turn++) { await page.locator(open).last().click({ timeout: 10000 }).catch(() => {}); await page.waitForTimeout(400); }
        await verifyArchive();
        const chooser = page.waitForEvent("filechooser", { timeout: 60000 });
        await session.panel("ui.menuBar.file").click();
        await page.locator('[id="command.app.remodel.s.remodel.remodeling@1/*#editor.importArtifactDocument"]').first().click({ timeout: 15000 });
        await (await chooser).setFiles(archive);
        record("file-selected", `${identity.bytes} bytes`);
        console.log(`explicit backup selected ${identity.bytes} verified bytes`);
        if (cancelling) {
          const overlay = page.locator("[data-semio-archive-import]");
          const work = overlay.getByText(/[1-9]\d* work units/);
          await work.waitFor({ state: "visible", timeout: 90000 });
          const activity = await work.innerText();
          assert(await overlay.locator("progress").getAttribute("value") === null, "replay presented an unstable total as a percentage");
          const cancelAt = Date.now();
          await overlay.getByRole("button", { name: "Cancel", exact: true }).click();
          await overlay.waitFor({ state: "hidden", timeout: 60000 });
          const restored = await results();
          assert(restored === empty, "cancelling imported or changed the visible document");
          return { archive: identity, activity, cancelMs: Date.now() - cancelAt, results: restored, events, native, samples: await page.evaluate(() => window.__backupProbeSamples) };
        }
        const deadline = Date.now() + horizonMs;
        let after = empty;
        while (after !== expected && Date.now() < deadline) {
          await noRefusal();
          await session.idle({ quiet: 8, timeout: Math.max(8, Math.ceil((deadline - Date.now()) / 1000)) });
          await noRefusal();
          after = await results();
        }
        assert(after === expected, `after import: ${after} instead of ${expected}`);
        await session.healthy();
        await noRefusal();
        return { archive: identity, results: after, events, native, horizonMs, samples: await page.evaluate(() => window.__backupProbeSamples) };
      } catch (error) {
        state.secondaryFailure = await secondaryFailureEvidence(session);
        state.secondaryFailure.backupProbe = { events, native, horizonMs, samples: await page.evaluate(() => window.__backupProbeSamples).catch(() => []), trace: session.console.filter(row => row.kind === "trace") };
        throw error;
      } finally {
        await page.evaluate(() => clearInterval(window.__backupProbeTimer)).catch(() => {});
        await pageCdp.detach().catch(() => {});
        await browserCdp.detach().catch(() => {});
      }
    },
  });
  process.exit((await runJourney([step])).passed ? 0 : 1);
}
