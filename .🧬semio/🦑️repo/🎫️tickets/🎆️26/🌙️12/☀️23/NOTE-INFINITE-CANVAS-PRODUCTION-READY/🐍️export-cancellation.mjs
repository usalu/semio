/** ⏹️ Cancels a real claimed Note export while its next native read is held. */
import { randomBytes } from "node:crypto";
import { PNG } from "pngjs";
import { chooseArgument, clearNote, deliver, insert, palette, persisted, scene, spot, stored, until } from "./🐍️journey-lib.mjs";
import { exportFormats } from "./🐍️export-checks.mjs";

export function installReadGate() {
  const postMessage = Worker.prototype.postMessage;
  const notices = new Set();
  const selector = "[data-semio-transient-notice]";
  const observer = new MutationObserver(records => {
    for (const record of records) {
      const target = record.target instanceof Element ? record.target : record.target.parentElement;
      const current = target?.closest(selector);
      if (current?.textContent) notices.add(current.textContent);
      for (const node of record.addedNodes) {
        if (!(node instanceof Element)) continue;
        const added = node.matches(selector) ? [node] : [...node.querySelectorAll(selector)];
        for (const notice of added) if (notice.textContent) notices.add(notice.textContent);
      }
    }
  });
  const clean = () => {
    observer.disconnect();
    Worker.prototype.postMessage = postMessage;
  };
  observer.observe(document.body, { childList: true, subtree: true, characterData: true });
  const gate = { held: false, closed: false, notices, resume() {}, restore: clean };
  window.__noteClaimedReadGate = gate;
  Worker.prototype.postMessage = function (message, ...options) {
    const event = message?.kind === "turn" && message.events?.length === 1 ? message.events[0] : null;
    const source = event?.payload;
    if (gate.held || event?.kind !== "mounted-download-control" || source?.action !== "read" || source.offset === "0") {
      return postMessage.call(this, message, ...options);
    }
    const worker = this;
    const receive = ({ data }) => {
      const ingress = data?.kind === "result" && data.ok ? data.value?.commandIngress : null;
      const receipt = ingress?.tag === "mounted-download-ack" ? ingress.val : null;
      if (receipt?.action === "cancel" && receipt.instance === source.instance &&
          receipt.activationGeneration === source.activationGeneration && receipt.operationId === source.operationId &&
          receipt.generation === source.generation && receipt.sourceClosed === true) gate.closed = true;
    };
    worker.addEventListener("message", receive);
    gate.held = true;
    gate.resume = () => {
      gate.resume = () => {};
      postMessage.call(worker, message, ...options);
    };
    gate.restore = () => {
      gate.resume();
      worker.removeEventListener("message", receive);
      clean();
    };
  };
}

export const exportCancellation = { optIn: true, async run(page, { check }) {
  const saved = await stored(page);
  await insert(page, "note.checklist", await spot(page, 0.3, 0.3));
  const baseline = await persisted(page, saved.digest);
  const before = (await scene(page)).document;
  const downloads = [];
  page.on("download", item => downloads.push(item.suggestedFilename()));
  await page.evaluate(installReadGate);
  const task = page.locator("[data-semio-task-manager-lane=documentTransfer]").filter({ hasText: /[.]png/i });
  try {
    await palette(page, "Export", /^Export…/);
    await chooseArgument(page, /^Format/, exportFormats().find(format => format.id === "png").en);
    await page.locator("[id^=command-][id$=-execute]").first().click();
    await page.waitForFunction(() => window.__noteClaimedReadGate.held, undefined, { timeout: 30000 });
    await palette(page, "Task Manager", /Task Manager/i);
    const progress = await task.locator("[data-semio-task-manager-progress]").getAttribute("data-semio-task-manager-progress", { timeout: 10000 });
    check("the task reports acknowledged bytes before the held read", Number(progress) > 0, progress);
    await task.locator("[data-semio-task-manager-cancel]").click({ timeout: 10000 });
    await task.and(page.locator("[data-semio-task-manager-state=cancelling]")).waitFor({ timeout: 10000 });
    await page.evaluate(() => window.__noteClaimedReadGate.resume());
    await page.waitForFunction(() => window.__noteClaimedReadGate.closed, undefined, { timeout: 30000 });
    await task.waitFor({ state: "detached", timeout: 10000 });
    check("the exact guest source closes without delivering a file", downloads.length === 0, downloads);
    const notices = await page.evaluate(() => [...window.__noteClaimedReadGate.notices]);
    check("cancellation does not announce a completed download", notices.every(text => !/\b(exported|downloaded|download completed)\b/i.test(text)), notices);
    const after = (await scene(page)).document;
    const checkpoint = await stored(page);
    check("cancellation preserves the note and its saved checkpoint", after.id === before.id &&
      JSON.stringify(after.blocks) === JSON.stringify(before.blocks) && checkpoint.digest === baseline.digest);
  } finally {
    await page.evaluate(() => window.__noteClaimedReadGate.restore());
  }
} };

/** 🧷️ Holds one ordinary download read and observes its own retirement admission. */
export function installOrdinaryReadGate() {
  const postMessage = Worker.prototype.postMessage;
  let first;
  let resume;
  let watch;
  const gate = { held: false, admitted: false, retirementRequests: 0,
    resume() { const send = resume; resume = undefined; send?.(); },
    restore() {
      gate.resume();
      if (watch) first.worker.removeEventListener("message", watch);
      Worker.prototype.postMessage = postMessage;
    },
  };
  window.__noteOrdinaryExportGate = gate;
  Worker.prototype.postMessage = function (message, ...options) {
    if (message?.kind === "takeSegmentedDownloadChunk" && !first) first = { worker: this, message };
    const sameSource = first?.worker === this && message?.actorId === first.message.actorId &&
      message?.instanceId === first.message.instanceId && message?.operationId === first.message.operationId;
    if (sameSource && message.kind === "takeSegmentedDownloadChunk" && message.requestId !== first.message.requestId && !gate.held) {
      gate.held = true;
      resume = () => postMessage.call(this, message, ...options);
      return;
    }
    if (sameSource && gate.held && message.kind === "retireSegmentedDownload") {
      gate.retirementRequests += 1;
      if (!watch) {
        watch = ({ data }) => {
          if (data?.kind !== "result" || data.requestId !== message.requestId) return;
          gate.admitted = data.ok === true;
        };
        this.addEventListener("message", watch);
      }
    }
    return postMessage.call(this, message, ...options);
  };
}

export const ordinaryExportCancellation = { async run(page, { check }) {
  await clearNote(page);
  const saved = await stored(page);
  const picture = new PNG({ width: 128, height: 128 });
  picture.data = randomBytes(picture.data.length);
  for (let alpha = 3; alpha < picture.data.length; alpha += 4) picture.data[alpha] = 255;
  const fixture = PNG.sync.write(picture).toString("base64");
  await deliver(page, "drop", { files: [{ name: "segments.png", type: "image/png", base64: fixture }] }, await spot(page, 0.3, 0.3));
  await until(page, all => all.some(block => block.kind === "image"), 20000);
  const baseline = await persisted(page, saved.digest);
  const before = (await scene(page)).document;
  const downloads = [];
  page.on("download", item => downloads.push(item.suggestedFilename()));
  await page.evaluate(installOrdinaryReadGate);
  const task = page.locator("[data-semio-task-manager-lane=documentTransfer]").filter({ hasText: /[.]png/i });
  try {
    await palette(page, "Export", /^Export…/);
    await chooseArgument(page, /^Format/, exportFormats().find(format => format.id === "png").en);
    await page.locator("[id^=command-][id$=-execute]").first().click();
    await page.waitForFunction(() => window.__noteOrdinaryExportGate.held, undefined, { timeout: 30000 });
    await palette(page, "Task Manager", /Task Manager/i);
    const progress = task.getByRole("progressbar");
    const bytes = await progress.getAttribute("data-semio-task-manager-progress", { timeout: 10000 });
    check("the task reports read bytes with an open-ended total", Number(bytes) > 0 && await progress.getAttribute("aria-valuenow") === null, bytes);
    await task.locator("[data-semio-task-manager-cancel]").click({ timeout: 10000 });
    await task.and(page.locator("[data-semio-task-manager-state=cancelling]")).waitFor({ timeout: 10000 });
    await page.evaluate(() => window.__noteOrdinaryExportGate.resume());
    await page.waitForFunction(() => window.__noteOrdinaryExportGate.admitted, undefined, { timeout: 30000 });
    await task.waitFor({ state: "detached", timeout: 10000 });
    const requests = await page.evaluate(() => window.__noteOrdinaryExportGate.retirementRequests);
    check("the host requests retirement of the original export exactly once", requests === 1, requests);
    check("a cancelled export delivers no file", downloads.length === 0, downloads);
    const after = (await scene(page)).document;
    const checkpoint = await stored(page);
    check("the note and its stored checkpoint survive cancellation", after.id === before.id &&
      JSON.stringify(after.blocks) === JSON.stringify(before.blocks) && checkpoint.digest === baseline.digest);
  } finally {
    await page.evaluate(() => window.__noteOrdinaryExportGate.restore());
  }
} };
