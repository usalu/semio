import { readLedger, waitLedger } from "./ledger-test-utils.mjs";
import { createServer } from "node:http";
import { execFileSync } from "node:child_process";
import { readFile, mkdir, mkdtemp, rm } from "node:fs/promises";
import { resolve, relative, isAbsolute, extname, sep } from "node:path";
import assert from "node:assert/strict";
import { chromium, firefox, webkit } from "playwright";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
function pcmDifference(reference, actual) {
  assert.equal(reference.length, actual.length, "WAV lengths differ");
  assert.ok(reference.length >= 44 && (reference.length - 44) % 2 === 0, "Invalid PCM length");
  for (const [offset, marker] of [[0,"RIFF"],[8,"WAVE"],[12,"fmt "],[36,"data"]]) {
    assert.equal(reference.toString("ascii",offset,offset+4),marker);
    assert.equal(actual.toString("ascii",offset,offset+4),marker);
  }
  assert.equal(reference.readUInt16LE(20),1);
  assert.equal(reference.readUInt16LE(34),16);
  assert.equal(reference.readUInt32LE(40),reference.length-44);
  assert.ok(reference.subarray(0,44).equals(actual.subarray(0,44)), "WAV format differs");
  let max=0, sum=0;
  const samples=(reference.length-44)/2;
  for(let offset=44;offset<reference.length;offset+=2){const delta=reference.readInt16LE(offset)-actual.readInt16LE(offset);max=Math.max(max,Math.abs(delta));sum+=delta*delta}
  return {max,rms:Math.sqrt(sum/samples)};
}
const built = process.argv[2];
const browserName = process.env.ACOUSTIC_TEST_BROWSER ?? "chromium";
const browserType = { chromium, firefox, webkit }[browserName];
if (!browserType) throw new Error("Unknown Acoustic test browser: " + browserName);

const root = resolve(process.cwd(), built ?? "✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const server = createServer(async (req, res) => {
  try {
    const path = resolve(root, "." + decodeURIComponent(new URL(req.url, "http://localhost").pathname));
    const name = relative(root, path);
    if (name === ".." || name.startsWith(".." + sep) || isAbsolute(name)) throw Error("Invalid path");
    const file = name ? path : resolve(root, "index.html");
    res.setHeader("Content-Type", { ".html": "text/html", ".mjs": "text/javascript", ".js": "text/javascript", ".css": "text/css", ".json": "application/json" }[extname(file)] || "application/octet-stream");
    res.end(await readFile(file));
  } catch {
    res.statusCode = 404;
    res.end();
  }
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
let browser, mainPage, peerPage, firefoxHome, reusedFirefoxHome=false;
let checkpoint = "launch browser";
try {
  const launch = browserName === "chromium" ? { channel: "chromium", headless: true } : { headless: true };
  if(browserName === "firefox"){
    const generated=resolve(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN/🗑️generated");
    await mkdir(generated,{recursive:true});
    reusedFirefoxHome=Boolean(process.argv[3]);
    firefoxHome=reusedFirefoxHome?resolve(process.argv[3]):await mkdtemp(resolve(generated,"firefox-home-"));
    if(!firefoxHome.startsWith(generated+sep))throw new Error("Firefox home must be inside the ticket generated folder");
    launch.env={...process.env,CFFIXED_USER_HOME:firefoxHome};
  }
  browser = await browserType.launch(launch);
  const context = await browser.newContext({ locale: "en-US" });
  if (browserName === "chromium") await context.addInitScript(() => {
    const Offline = globalThis.OfflineAudioContext;
    if (!Offline) return;
    globalThis.diagnosticPanners = [];
    globalThis.OfflineAudioContext = class extends Offline {
      constructor(...args) { super(...args); this.panners = []; }
      createPanner() { const node = super.createPanner(); this.panners.push(node); return node; }
      startRendering() {
        globalThis.diagnosticPanners.push(this.panners.map((node) => [node.positionX.value, node.positionY.value, node.positionZ.value, node.panningModel]));
        return super.startRendering();
      }
    };
  });
  await context.addInitScript(() => {
    const NativeWorker = globalThis.Worker;
    globalThis.heldAnalysisTerminations = 0;
    globalThis.Worker = class extends NativeWorker {
      constructor(url, options) {
        super(url, options);
        this.holdAnalysis = globalThis.holdAnalysisWorker && String(url).endsWith("/analysis-export.worker.js");
      }
      postMessage(...args) {
        if (!this.holdAnalysis) super.postMessage(...args);
        else {
          this.heldAnalysisRequest = args[0];
          globalThis.heldAnalysisWorker = this;
        }
      }
      terminate() {
        if (this.holdAnalysis) globalThis.heldAnalysisTerminations += 1;
        super.terminate();
      }
    };
  });
  context.setDefaultTimeout(12_000);
  const page = mainPage = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  checkpoint = "open studio";
  await page.goto("http://127.0.0.1:" + server.address().port + "/");
  await page.getByRole("heading", { name: "Hear the space before it exists." }).waitFor();
  await page.getByText("Empty rectangular room with specular early reflections and a diffuse late tail.").waitFor();
  await page.getByText(/Room-wide Sabine and Eyring RT60 estimates/).waitFor();
  await page.locator('[data-path="room.width"]').fill("7");
  await page.locator('[data-path="room.width"]').dispatchEvent("change");
  await waitLedger(page,record=>record?.revision>=1,"initial revision");
  await page.reload({ waitUntil: "domcontentloaded", timeout: 30_000 });
  await page.waitForFunction(() => document.querySelector('[data-path="room.width"]')?.value === "7", null, { polling: 100 });
  checkpoint = "same-origin editing";
  const peer = peerPage = await context.newPage();
  peer.on("pageerror", (error) => errors.push(error.message));
  await peer.goto(page.url());
  const width = '[data-path="room.width"]';
  const saveWidth = async (target, value) => {
    await target.locator(width).fill(value);
    await target.locator(width).dispatchEvent("change");
  };
  await peer.waitForFunction((selector) => document.querySelector(selector)?.value === "7", width, { polling: 100 });
  await peer.locator('[data-select="mode"]').selectOption("direct");
  checkpoint = "same-origin transaction acquisition";
  await page.evaluate(() => new Promise((resolve,reject) => {
    const open=indexedDB.open("semio-acoustic-room",1);
    open.onerror=()=>reject(open.error);
    open.onsuccess=()=>{
      const db=open.result,transaction=db.transaction("ledger","readwrite"),store=transaction.objectStore("ledger");
      let holding=true;
      globalThis.releaseRoomTransaction=()=>{holding=false};
      transaction.oncomplete=()=>db.close();transaction.onerror=()=>reject(transaction.error);
      let announced=false;
      const pump=()=>{const request=store.get("semio-acoustic-room-journal");request.onerror=()=>reject(request.error);request.onsuccess=()=>{if(!announced){announced=true;resolve()}if(holding)pump()}};
      pump();
    };
  }));
  await Promise.all([saveWidth(page, "8"), saveWidth(peer, "9")]);
  await page.evaluate(() => globalThis.releaseRoomTransaction());
  checkpoint = "same-origin revision 2";
  const record=await waitLedger(page,value=>value?.revision===2,"same-origin revision 2");
  const canonical=String(record.events.at(-1).event.change.width);
  assert.ok(canonical === "8" || canonical === "9");
  for (const browserPage of [page, peer]) {
    checkpoint = browserPage===page ? "same-origin main convergence" : "same-origin peer convergence";
    await browserPage.waitForFunction(({ selector, value }) => document.querySelector(selector).value === value, { selector: width, value: canonical }, {polling:100});
    assert.deepEqual(await readLedger(browserPage),record,"each tab reads the same authoritative ledger");
  }
  assert.equal(await peer.locator('[data-select="mode"]').inputValue(), "direct");
  assert.equal(await page.locator('[data-select="mode"]').inputValue(), "room");
  await saveWidth(page, "7");
  checkpoint = "same-origin revision 3";
  await waitLedger(page,record=>record?.revision===3,"same-origin revision 3");
  await peer.close();

  checkpoint = "project import and undo";
  const fixture = JSON.parse(await readFile(resolve(process.cwd(), "✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), "utf8"));
  const portablePicker = page.locator('[data-file="project"]');
  assert.match(await portablePicker.getAttribute("accept"), /(?:^|,)\.acoustic(?:,|$)/);
  const beforeDuplicate = await portablePicker.elementHandle();
  const duplicate = JSON.stringify(fixture.scene).replace('"width"', '"width":40,"\\u0077idth"');
  await portablePicker.setInputFiles({
    name: "duplicate.acoustic",
    mimeType: "application/json",
    buffer: Buffer.from(duplicate),
  });
  await page.locator('.top-right [role="status"]').filter({ hasText: "Could not import this project." }).waitFor();
  assert.equal(await beforeDuplicate.evaluate(input => input.isConnected && input.value === ""), true);
  await beforeDuplicate.dispose();
  assert.equal(await page.locator(width).inputValue(), "7");
  const invalidScene = structuredClone(fixture.scene);
  invalidScene.sources[0].id = "\ud800";
  await portablePicker.setInputFiles({
    name: "invalid.acoustic",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(invalidScene)),
  });
  await page.locator('.top-right [role="status"]').filter({ hasText: "Could not import this project." }).waitFor();
  assert.equal(await page.locator(width).inputValue(), "7");
  fixture.scene.sources[0].id = "🎧".repeat(128);
  await portablePicker.setInputFiles({
    name: "scene.acoustic",
    mimeType: "application/json",
    buffer: Buffer.from("\ufeff" + JSON.stringify(fixture.scene)),
  });
  await page.waitForFunction(() => document.querySelector('[data-path="room.width"]').value === "10");
  const [sceneFile] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export room (.acoustic)", exact: true }).click()]);
  assert.equal(sceneFile.suggestedFilename(), "semio-room.acoustic");
  const sceneBytes = Buffer.concat(await (await sceneFile.createReadStream()).toArray());
  assert.deepEqual(JSON.parse(sceneBytes.toString("utf8")), fixture.scene);
  await page.locator('[data-action="undo"]').click();
  await page.waitForFunction((selector) => document.querySelector(selector).value === "7", width);

  await page.locator('[data-action="reference-capture"]').click();
  assert.equal(await page.locator('[data-action="audition-reference"]').isEnabled(), true);
  await page.locator('[data-action="audition-reference"]').click();
  assert.equal(await page.locator('[data-action="audition-reference"]').getAttribute("aria-pressed"), "true");
  await saveWidth(page, "8");
  await waitLedger(page,record=>record?.events.at(-1)?.event?.change?.width===8,"width 8");
  const comparison = page.locator("section.analysis-card").filter({ has: page.locator('[data-action="reference-capture"]') });
  const metrics = comparison.locator("tbody tr").first().locator("td");
  assert.notEqual(await metrics.nth(0).innerText(), await metrics.nth(1).innerText());
  const readAudition = async () => {
    try {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator('[data-action="wav"]').click()]);
      return Buffer.concat(await (await download.createReadStream()).toArray());
    } catch (error) {
      console.error("WAV state:", await page.evaluate(() => ({
        mode: document.querySelector('[data-select="mode"]')?.value,
        notice: document.querySelector("[data-audio-status]")?.textContent,
        button: document.querySelector('[data-action="wav"]')?.textContent,
        disabled: document.querySelector('[data-action="wav"]')?.disabled,
        renderedGraphs: globalThis.diagnosticPanners?.length,
        activation: navigator.userActivation?.isActive,
      })));
      throw error;
    }
  };
  checkpoint = "reference WAV download";
  const referenceWave = await readAudition();
  await page.locator('[data-action="audition-current"]').click();
  checkpoint = "current WAV download";
  const currentWave = await readAudition();
  assert.equal(referenceWave.toString("ascii", 0, 4), "RIFF");
  assert.equal(currentWave.toString("ascii", 0, 4), "RIFF");
  assert.equal(referenceWave.equals(currentWave), false);

  const listeningMode = page.locator('[data-select="mode"]');
  await listeningMode.selectOption("direct");
  checkpoint = "direct WAV download";
  const directWave = await readAudition();
  assert.equal(directWave.toString("ascii", 0, 4), "RIFF");
  assert.ok(directWave.length < currentWave.length, "Direct sound must omit the room's reverberation tail.");
  assert.ok(directWave.subarray(44).some((value) => value !== 0), "Direct sound must contain the modeled arrival.");
  await listeningMode.selectOption("dry");
  checkpoint = "dry WAV download";
  const dryWave = await readAudition();
  assert.ok(dryWave.length > 48, "Dry must include enough silence for audio decoders.");
  assert.equal(dryWave.readUInt32LE(24), 48000);
  assert.deepEqual([dryWave.readInt16LE(44), dryWave.readInt16LE(46)], [32767, 32767]);
  assert.ok(dryWave.subarray(48).every((value) => value === 0));
  const dryChannels = await page.evaluate(async (bytes) => {
    const Offline = globalThis.OfflineAudioContext ?? globalThis.webkitOfflineAudioContext;
    return (await new Offline(2, 128, 48000).decodeAudioData(Uint8Array.from(bytes).buffer)).numberOfChannels;
  }, Array.from(dryWave));
  assert.equal(dryChannels, 2, "The browser must decode the exported dry reference.");
  await listeningMode.selectOption("room");

  await saveWidth(page, "7");
  await waitLedger(page,record=>record?.events.at(-1)?.event?.change?.width===7,"width 7");
  await page.locator('[data-action="audition-current"]').click();
  assert.equal(await page.locator('[data-action="audition-current"]').getAttribute("aria-pressed"), "true");
  await page.reload({ waitUntil: "domcontentloaded", timeout: 30_000 });
  await page.waitForFunction(() => document.querySelector('[data-path="room.width"]')?.value === "7");
  assert.equal(await page.locator('[data-action="audition-reference"]').isEnabled(), true);
  await page.locator('[data-action="reference-clear"]').click();
  assert.equal(await page.locator('[data-action="audition-reference"]').isDisabled(), true);

  await page.locator('[data-action="reference-capture"]').click();
  checkpoint = "original heading WAV download";
  const originalHeadingWave = await readAudition();
  const originalPanners = await page.evaluate(() => globalThis.diagnosticPanners?.at(-1));
  checkpoint = "sync listener heading";
  const orientationPeer = await context.newPage();
  orientationPeer.on("pageerror", (error) => errors.push(error.message));
  await orientationPeer.goto(page.url());
  const heading = page.locator('[data-path="receiver.heading"]');
  await heading.fill("90");
  await heading.dispatchEvent("change");
  await waitLedger(page,record=>{const change=record?.events.at(-1)?.event?.change;return change?.type==="setReceiverHeading"&&change.heading===90},"listener heading");
  await orientationPeer.waitForFunction(() => document.querySelector('[data-path="receiver.heading"]')?.value === "90",null,{polling:100});
  await orientationPeer.close();
  checkpoint = "turned-listener WAV download";
  const turnedWave = await readAudition();
  const changedHeading = pcmDifference(originalHeadingWave, turnedWave);
  assert.ok(changedHeading.max > 32 && changedHeading.rms > 1, "Turning the listener should change the PCM: " + JSON.stringify(changedHeading));
  await page.locator('[data-action="audition-reference"]').click();
  assert.equal(await page.locator('[data-action="audition-reference"]').getAttribute("aria-pressed"), "true");
  assert.equal(await page.locator('[data-action="audition-current"]').getAttribute("aria-pressed"), "false");
  checkpoint = "restored reference WAV download";
  const restoredWave = await readAudition();
  const restoredHeading = pcmDifference(originalHeadingWave, restoredWave);
  if (!(restoredHeading.max <= 2 && restoredHeading.rms < 0.1)) {
    const state = await page.evaluate(() => ({
      currentHeading: document.querySelector('[data-path="receiver.heading"]')?.value,
      referenceHeadings: JSON.parse(localStorage.getItem("semio-acoustic-reference") || "null")?.receivers.map((receiver) => ({ id: receiver.id, heading: receiver.heading })),
      referencePressed: document.querySelector('[data-action="audition-reference"]')?.getAttribute("aria-pressed"),
      currentPressed: document.querySelector('[data-action="audition-current"]')?.getAttribute("aria-pressed"),
      panners: globalThis.diagnosticPanners?.at(-1),
    }));
    console.error("Reference WAV diagnostics:", JSON.stringify({ restoredHeading, versusTurned: pcmDifference(turnedWave, restoredWave), samePanners: JSON.stringify(originalPanners) === JSON.stringify(state.panners), originalPanners, ...state }));
  }
  assert.ok(restoredHeading.max <= 2 && restoredHeading.rms < 0.1, "Reference PCM should match within quantization tolerance: " + JSON.stringify(restoredHeading));
  await page.locator('[data-action="reference-clear"]').click();

  checkpoint = "project JSON export";
  const [projectDownload] = await Promise.all([page.waitForEvent("download"), page.locator('[data-action="export"]').click()]);
  assert.equal(projectDownload.suggestedFilename(), "semio-acoustic.json");
  const projectBytes = Buffer.concat(await (await projectDownload.createReadStream()).toArray());
  const portable = JSON.parse(projectBytes);
  assert.equal(portable.project.scene.room.width, 7);
  assert.equal(portable.project.scene.receivers[portable.project.receiver].heading, 90);
  assert.equal(portable.project.mode, "room");
  assert.equal(Object.hasOwn(portable.project, "coverage"), false);
  await page.locator('[data-select="mode"]').selectOption("direct");
  await page.locator('[data-file="project"]').setInputFiles({ name: "project.json", mimeType: "application/json", buffer: projectBytes });
  await page.waitForFunction(() => document.querySelector('[data-select="mode"]').value === "room");

  await page.locator('[data-select="signal"]').selectOption("noise");
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor();
  await page.getByText("Playing", { exact: true }).waitFor();
  await page.locator('[data-select="mode"]').selectOption("direct");
  await page.locator('[data-action="add-source"]').click();
  await page.waitForFunction(() => document.querySelector('[data-select="source"]').options.length === 2);
  await page.locator('[data-action="add-receiver"]').click();
  await page.waitForFunction(() => document.querySelector('[data-select="receiver"]').options.length === 2);
  const scope = page.locator('[data-select="audioScope"]');
  await scope.selectOption("all");
  assert.equal(await scope.inputValue(), "all");
  await page.locator('[data-select="mode"]').selectOption("dry");
  assert.equal(await scope.isDisabled(), true);
  await page.locator('[data-select="mode"]').selectOption("direct");
  assert.equal(await scope.isEnabled(), true);
  const decayBand = page.locator('[data-select="decayBand"]');
  await decayBand.selectOption("3");
  assert.equal(await decayBand.inputValue(), "3");
  await page.getByText("Energy decay over time", { exact: true }).waitFor();
  const resolution = page.locator('[data-select="coverageResolution"]');
  assert.equal(await resolution.inputValue(), "12");
  await resolution.selectOption("20");
  const height = page.locator("[data-coverage-height]");
  await height.fill("0.8");
  await height.dispatchEvent("change");
  await page.getByRole("button", { name: "Use listener height" }).click();
  assert.equal(await height.inputValue(), await page.locator('[data-path="receiver.position.z"]').inputValue());
  await page.evaluate(() => {
    let count = 0;
    const observer = new MutationObserver(records => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (!(node instanceof Element)) continue;
          count += Number(node.matches("[data-coverage-grid]")) + node.querySelectorAll("[data-coverage-grid]").length;
        }
      }
    });
    observer.observe(document.querySelector("#app"), { childList: true, subtree: true });
    globalThis.acousticCoverageGridCreations = () => { observer.disconnect(); return count; };
  });
  await page.getByRole("button", { name: "Calculate coverage" }).click();
  await page.getByText("Coverage complete", { exact: true }).waitFor();
  assert.equal(await page.locator("[data-coverage-cell]").count(), 400);
  assert.equal(await page.evaluate(() => globalThis.acousticCoverageGridCreations()), 1, "Coverage progress keeps one grid mounted.");
  const grid = page.locator("[data-coverage-grid]");
  const activeCell = page.locator("#coverage-cell-description");
  const firstCell = await activeCell.innerText();
  const mountedGrid = await grid.elementHandle();
  const mountedReadout = await activeCell.elementHandle();
  await grid.focus();
  await page.keyboard.press("ArrowRight");
  assert.notEqual(await activeCell.innerText(), firstCell);
  assert.ok(await mountedGrid.evaluate(node => node === document.activeElement));
  assert.ok(await mountedReadout.evaluate(node => node.isConnected));
  const secondCell = await activeCell.innerText();
  await page.evaluate(() => document.querySelector('[data-action="paths"]').click());
  assert.equal(await grid.evaluate((element) => document.activeElement === element), true, "Full editor renders preserve coverage keyboard focus.");
  await page.keyboard.press("ArrowRight");
  assert.notEqual(await activeCell.innerText(), secondCell);
  await page.evaluate(() => document.querySelector('[data-action="paths"]').click());
  await page.locator('[data-select="coverageMetric"]').selectOption("clarity50");
  assert.equal(await page.locator("[data-coverage-cell]").count(), 400);

  checkpoint = "coverage CSV export";
  const [coverageDownload] = await Promise.all([page.waitForEvent("download"), page.locator('[data-action="coverage-export"]').click()]);
  assert.equal(coverageDownload.suggestedFilename(), "semio-acoustic-coverage.csv");
  const coverageCsv = Buffer.concat(await (await coverageDownload.createReadStream()).toArray()).toString();
  const coverageLines = coverageCsv.trimEnd().split(/\r?\n/);
  assert.equal(coverageLines.length, 401);
  assert.match(coverageLines[0], /C50 \(dB\)/);
  assert.equal(coverageLines[1].split(",").length, 6);

  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await page.getByRole("button", { name: "Play", exact: true }).waitFor();
  checkpoint = "cancel analytics CSV export";
  const analysisDownloads = [];
  const countAnalysisDownload = (download) => analysisDownloads.push(download.suggestedFilename());
  page.on("download", countAnalysisDownload);
  await page.evaluate(() => { globalThis.holdAnalysisWorker = true; });
  const startReport = page.getByRole("button", { name: "Export all pairs as CSV", exact: true });
  const cancelReport = page.locator('[data-action="csv-cancel"]');
  await startReport.focus();
  await page.keyboard.press("Enter");
  await page.locator("[data-analysis-export-status]").waitFor();
  assert.equal(await cancelReport.evaluate((element) => document.activeElement === element), true);
  await page.keyboard.press("Enter");
  assert.equal(await startReport.evaluate((element) => document.activeElement === element), true);
  assert.equal(await page.evaluate(() => globalThis.heldAnalysisTerminations), 1);
  assert.deepEqual(analysisDownloads, []);
  checkpoint = "invalidate a running analysis CSV after a room edit";
  await startReport.click();
  const reportTemp = page.locator('[data-path="room.temperature"]');
  const previousTemperature = await reportTemp.inputValue();
  const reportTemperature = Number(previousTemperature) + 1;
  await reportTemp.fill(String(reportTemperature));
  await reportTemp.dispatchEvent("change");
  await waitLedger(page, record => {
    const change = record?.events.at(-1)?.event?.change;
    return change?.type === "setTemperature" && change.temperature === reportTemperature;
  }, "temperature edit during report");
  const staleNotice = page.getByText("Room changed. Export the analysis again.", { exact: true });
  await staleNotice.waitFor();
  assert.equal(await page.evaluate(() => globalThis.heldAnalysisTerminations), 2);
  await page.evaluate(() => {
    const worker = globalThis.heldAnalysisWorker;
    worker.onmessage({ data: { id: worker.heldAnalysisRequest.id, type: "done", csv: "stale report" } });
    globalThis.holdAnalysisWorker = false;
  });
  assert.deepEqual(analysisDownloads, []);
  assert.equal(await page.locator('[data-action="csv-download"]').isHidden(), true);
  checkpoint = "analytics CSV export";
  await page.evaluate(() => {
    const click = HTMLAnchorElement.prototype.click;
    globalThis.blockedReportDownloads = 0;
    globalThis.blockAutomaticReportDownload = true;
    HTMLAnchorElement.prototype.click = function () {
      if (globalThis.blockAutomaticReportDownload && this.download === "semio-acoustic-analysis.csv") {
        globalThis.blockedReportDownloads += 1;
        return;
      }
      return click.call(this);
    };
  });
  await startReport.click();
  const readyReport = page.locator('[data-action="csv-download"]');
  await readyReport.waitFor();
  assert.equal(await page.evaluate(() => globalThis.blockedReportDownloads), 1);
  assert.deepEqual(analysisDownloads, []);
  await page.evaluate(() => { globalThis.blockAutomaticReportDownload = false; });
  const [download] = await Promise.all([page.waitForEvent("download"), readyReport.press("Enter")]);
  assert.equal(download.suggestedFilename(), "semio-acoustic-analysis.csv");
  page.off("download", countAnalysisDownload);
  assert.deepEqual(analysisDownloads, ["semio-acoustic-analysis.csv"]);
  const csv = await (await download.createReadStream()).toArray();
  assert.match(Buffer.concat(csv).toString(), /direct arrival/);
  assert.match(Buffer.concat(csv).toString(), /"4000"/);
  assert.equal(Buffer.concat(csv).toString().split("\r\n").length, 29);
  assert.match(Buffer.concat(csv).toString(), /T30 \(s\)/);
  assert.match(Buffer.concat(csv).toString(), /"Sabine RT60 \(s\)","Eyring RT60 \(s\)"/);
  assert.match(Buffer.concat(csv).toString(), /"Ts \(ms\)"/);
  checkpoint = "invalidate a prepared analysis CSV after undo";
  await page.locator('[data-action="undo"]').click();
  await staleNotice.waitFor();
  assert.equal(await readyReport.isHidden(), true);
  assert.equal(await reportTemp.inputValue(), previousTemperature);
  checkpoint = "arrivals CSV export";
  const [arrivalsDownload] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download arrival paths CSV" }).click(),
  ]);
  assert.equal(arrivalsDownload.suggestedFilename(), "semio-acoustic-arrivals.csv");
  const arrivalRows = Buffer.concat(await (await arrivalsDownload.createReadStream()).toArray()).toString().split("\r\n");
  assert.match(arrivalRows[0], /"ordered surfaces","arrival time \(ms\)"/);
  assert.match(arrivalRows[0], /"energy 4000 Hz \(relative\)"$/);
  assert.match(arrivalRows[1], /,"direct","0","",/);
  assert.ok(arrivalRows.slice(2).some((row) => row.includes(',"reflection","2",')));
  checkpoint = "WAV cancellation with an unfinished native render";
  const wavButton = page.locator('[data-action="wav"]');
  const idleWavLabel = await wavButton.textContent();
  await page.evaluate(() => {
    const original = window.OfflineAudioContext;
    const Backend = original ?? window.webkitOfflineAudioContext;
    window.OfflineAudioContext = function (...args) {
      const context = new Backend(...args);
      const render = context.startRendering.bind(context);
      context.startRendering = () => new Promise((resolve, reject) => {
        window.acousticReleaseTestRender = () => {
          delete window.acousticReleaseTestRender;
          window.OfflineAudioContext = original;
          render().then(resolve, reject);
        };
      });
      return context;
    };
  });
  const wavDownloads = [];
  const recordWav = (download) => wavDownloads.push(download.suggestedFilename());
  page.on("download", recordWav);
  try {
    await wavButton.click();
    await page.waitForFunction(() => typeof window.acousticReleaseTestRender === "function");
    await wavButton.click();
    await page.waitForFunction((label) => {
      const button = document.querySelector('[data-action="wav"]');
      return button?.textContent === label && !button.disabled;
    }, idleWavLabel);
    assert.deepEqual(wavDownloads, []);
    await page.evaluate(() => window.acousticReleaseTestRender());
  } finally {
    await page.evaluate(() => window.acousticReleaseTestRender?.());
  }
  checkpoint = "final WAV export";
  const [wav] = await Promise.all([page.waitForEvent("download"), wavButton.click()]);
  page.off("download", recordWav);
  assert.deepEqual(wavDownloads, ["semio-impulse-response.wav"]);
  assert.equal(wav.suggestedFilename(), "semio-impulse-response.wav");
  const wave = Buffer.concat(await (await wav.createReadStream()).toArray());
  assert.equal(wave.toString("ascii", 0, 4), "RIFF");
  assert.equal(wave.readUInt16LE(22), 2);
  assert.ok(
    wave.subarray(44).some((byte) => byte !== 0),
    "The staged impulse response contains audible samples.",
  );

  const profile = page.locator(".absorption-profile");
  const point = profile.locator('[data-profile-point="3"]');
  const coefficient = page.locator('[data-path="boundary.3"]');
  const originalCoefficient = await coefficient.inputValue();
  const originalY = await point.getAttribute("cy");
  assert.equal(await page.locator('[data-preset="material"] optgroup').count(), 3);
  assert.equal(await profile.locator("button.profile-band").count(), 6);
  await profile.locator('button[data-band="3"]').click();
  assert.equal(await coefficient.evaluate((input) => input === document.activeElement), true);
  await coefficient.fill(originalCoefficient === "0.61" ? "0.62" : "0.61");
  await coefficient.dispatchEvent("change");
  await waitLedger(page,record=>record?.events.at(-1)?.event?.change?.type==="setAbsorption","absorption change");
  assert.notEqual(await point.getAttribute("cy"), originalY);
  await profile.locator('[data-action="profile-undo"]').click();
  await waitLedger(page,record=>record?.events.at(-1)?.kind==="room.undone","undo");
  assert.equal(await coefficient.inputValue(), originalCoefficient);
  assert.equal(await point.getAttribute("cy"), originalY);

  await page.locator("[data-language-select]").selectOption("de");
  await page.getByRole("button", { name: "Raum exportieren (.acoustic)", exact: true }).waitFor();
  await page.getByRole("heading", { name: "Den Raum hören, bevor er entsteht." }).waitFor();
  await page.getByText("Leerer Quaderraum mit spiegelnden frühen Reflexionen und diffusem Nachhall.").waitFor();
  await page.getByText(/Raumweite Sabine- und Eyring-RT60-Schätzungen/).waitFor();
  await page.getByRole("button", { name: "Ankunftswege als CSV herunterladen" }).waitFor();
  await page.getByText(/^Schwerpunktzeit Ts: .* ms$/).waitFor();
  await page.setViewportSize({ width: 390, height: 844 });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.locator("[data-language-select]").selectOption("en");

  await page.locator(".band-details summary").click();
  await page.getByRole("region", { name: "Octave-band metrics" }).getByRole("columnheader", { name: "Frequency (Hz)" }).waitFor();
  await page.getByRole("columnheader", { name: "Centre time Ts (ms)" }).waitFor();
  await page.getByRole("columnheader", { name: "Eyring RT60 (s)" }).waitFor();
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.addScriptTag({ path: require.resolve("axe-core/axe.min.js") });
  const audit = () =>
    page.evaluate(async () =>
      (await axe.run({ runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] } })).violations.map(({ id, nodes }) => ({ id, nodes: nodes.map(({ target, failureSummary }) => ({ target, failureSummary })) })),
    );
  assert.deepEqual(await audit(), []);
  const pathSelector = page.getByLabel("Inspect a sound path");
  const secondOrder = await pathSelector.locator("option").evaluateAll((options) => options.find(({ value }) => value.includes(">"))?.value);
  assert.ok(secondOrder);
  await pathSelector.selectOption(secondOrder);
  assert.equal(await page.locator("[data-inspected-path]").count(), 1);
  await page.getByText(/Relative energy:/).waitFor();
  await page.getByRole("button", { name: "3D view" }).click();
  assert.equal(await page.locator("[data-inspected-path]").count(), 1);
  assert.deepEqual(await audit(), []);
  const orbit = page.locator("[data-orbit]");
  assert.equal(await orbit.getAttribute("tabindex"), "0");
  assert.match(await orbit.getAttribute("aria-label"), /arrow keys/);
  const polygon = () => orbit.locator("polygon").getAttribute("points");
  let before = await polygon();
  await orbit.focus();
  await page.evaluate(() => document.querySelector('[data-action="paths"]').click());
  assert.equal(await orbit.evaluate((element) => document.activeElement === element), true, "Full editor renders preserve 3D orbit keyboard focus.");
  await page.evaluate(() => document.querySelector('[data-action="paths"]').click());
  await page.keyboard.press("ArrowRight");
  assert.notEqual(await polygon(), before);
  before = await polygon();
  await page.keyboard.press("+");
  assert.notEqual(await polygon(), before);
  before = await polygon();
  const box = await orbit.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2 + 40, box.y + box.height / 2 + 20, { steps: 4 });
  await page.mouse.up();
  assert.notEqual(await polygon(), before);
  checkpoint = "select the pair from the 3D preview";
  const sourceSelect = page.locator('[data-select="source"]');
  const receiverSelect = page.locator('[data-select="receiver"]');
  const initialSource = Number(await sourceSelect.inputValue());
  const initialReceiver = Number(await receiverSelect.inputValue());
  const earlierRevision = (await readLedger(page)).revision;
  await sourceSelect.selectOption(String(1 - initialSource));
  const otherSource = page.locator('[data-path="source.position.y"]');
  await otherSource.fill("1");
  await otherSource.dispatchEvent("change");
  await waitLedger(page, (record) => record?.revision === earlierRevision + 1, "separate 3D source markers");
  await sourceSelect.selectOption(String(initialSource));
  const beforePreview = await readLedger(page);
  const sourceMarker = page.getByRole("button", { name: `Source ${2 - initialSource}`, exact: true });
  const receiverMarker = page.getByRole("button", { name: `Listener ${2 - initialReceiver}`, exact: true });
  const pairDistance = page.locator('.main .metrics article.metric').nth(1).locator('strong');
  const previousDistance = await pairDistance.innerText();
  await sourceMarker.click();
  assert.equal(await sourceSelect.inputValue(), String(1 - initialSource));
  assert.notEqual(await pairDistance.innerText(), previousDistance);
  assert.equal(await sourceMarker.getAttribute("aria-pressed"), "true");
  await receiverMarker.focus();
  await page.keyboard.press("Space");
  assert.equal(await receiverSelect.inputValue(), String(1 - initialReceiver));
  assert.equal(await receiverMarker.getAttribute("aria-pressed"), "true");
  assert.equal(await receiverMarker.evaluate((element) => document.activeElement === element), true);
  assert.deepEqual(await readLedger(page), beforePreview, "Preview selections leave authored room history intact.");
  await sourceSelect.selectOption(String(initialSource));
  await receiverSelect.selectOption(String(initialReceiver));
  await page.getByRole("button", { name: "Top view" }).click();
  assert.equal(await page.locator("[data-orbit]").count(), 0);
  assert.equal(await page.locator('[data-action="view-plan"]').getAttribute("aria-pressed"), "true");
  const unnamed = await page.locator("button").evaluateAll((nodes) => nodes.filter((n) => !n.disabled && !(n.getAttribute("aria-label") || n.textContent.trim())).length);
  assert.equal(unnamed, 0);
  const temperature = page.locator('[data-path="room.temperature"]');
  assert.equal(await temperature.inputValue(), "20");
  await temperature.fill("40");
  await temperature.dispatchEvent("change");
  await waitLedger(page,record=>record?.events.at(-1)?.event?.change?.type==="setTemperature","temperature change");
  assert.match(await page.locator("[data-sound-speed]").innerText(), /354\.5 m\/s/);
  const seek = page.locator("[data-arrival-seek]");
  const cursor = page.locator("[data-arrival-cursor]");
  const initialCursor = await cursor.getAttribute("x1");
  await seek.evaluate((input) => {
    input.value = String(Number(input.max) / 2);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  assert.notEqual(await cursor.getAttribute("x1"), initialCursor);
  assert.match(await seek.getAttribute("aria-valuetext"), /ms$/);
  await page.locator('[data-action="arrival-play"]').click();
  await page.waitForFunction(() => {
    const input = document.querySelector("[data-arrival-seek]");
    return input && Math.abs(Number(input.max) - Number(input.value)) < 0.001;
  });

  await page.reload({ waitUntil: "domcontentloaded", timeout: 30_000 });
  await page.waitForFunction(() => document.querySelector('[data-path="room.temperature"]')?.value === "40");
  assert.equal(await resolution.inputValue(), "20");
  assert.equal(await temperature.inputValue(), "40");
  assert.equal(await page.locator('[data-select="coverageMetric"]').inputValue(), "clarity50");
  assert.equal(await height.inputValue(), await page.locator('[data-path="receiver.position.z"]').inputValue());
  if (!built) {
    const result = await page.evaluate(async () => {
      const { exportImpulseResponse } = await import("./audio.mjs");
      const direct = { energy: 0.03, delay: 0.01, direction: { x: 1, y: 0, z: 0 } };
      const late = [{ energy: 0.02, rt60: 0.5, start: 0.08 }];
      const pair = { direct, reflections: [], late };
      const bands = [{ frequency: 1000 }];
      async function render(heading, mode) {
        const blob = await exportImpulseResponse(pair, bands, { heading, mode });
        const view = new DataView(await blob.arrayBuffer());
        const sampleRate = view.getUint32(24, true);
        const length = (view.byteLength - 44) / 4;
        const energy = (channel, start, end) => {
          let result = 0;
          for (let frame = Math.floor(start * sampleRate); frame < Math.min(length, end * sampleRate); frame += 1) {
            result += (view.getInt16(44 + 4 * frame + 2 * channel, true) / 32768) ** 2;
          }
          return result;
        };
        return { type: blob.type, left: energy(0, 0, 0.07), right: energy(1, 0, 0.07), tail: energy(0, 0.15, 0.3) };
      }
      async function spectrum() {
        const octaves = [{ frequency: 125 }, { frequency: 4000 }];
        const bandPath = { ...direct, energy: 0.01, bands: [0.01, 0.01] };
        const flat = await exportImpulseResponse({ ...pair, direct: bandPath }, octaves, { mode: "direct" });
        const shapedPath = { ...bandPath, energy: 0.0050005, bands: [0.01, 0.000001] };
        const shaped = await exportImpulseResponse({ ...pair, direct: shapedPath }, octaves, { mode: "direct" });
        const inputs = [new DataView(await flat.arrayBuffer()), new DataView(await shaped.arrayBuffer())];
        const magnitude = (wave, frequency) => {
          const length = (wave.byteLength - 44) / 4;
          const sampleRate = wave.getUint32(24, true);
          let real = 0;
          let imaginary = 0;
          for (let i = 0; i < length; i += 1) {
            const value = wave.getInt16(46 + i * 4, true);
            const phase = (2 * Math.PI * frequency * i) / sampleRate;
            real += value * Math.cos(phase);
            imaginary += value * Math.sin(phase);
          }
          return Math.hypot(real, imaginary);
        };
        const ratio = (frequency) => magnitude(inputs[1], frequency) / magnitude(inputs[0], frequency);
        return { low: ratio(80), high: ratio(6000) };
      }
      async function mix() {
        const first = { sourceId: "left", receiverId: "listener", direct: { ...direct, energy: 0.01 }, reflections: [], late: [] };
        const second = { sourceId: "right", receiverId: "listener", direct: { ...direct, energy: 0.015, delay: 0.038, direction: { x: -1, y: 0, z: 0 } }, reflections: [], late: [] };
        const renderPcm = async (target) => new DataView(await (await exportImpulseResponse(target, bands, { mode: "direct" })).arrayBuffer());
        const [left, right, mixed] = [await renderPcm(first), await renderPcm(second), await renderPcm([first, second])];
        const getSample = (wave, offset) => (offset < wave.byteLength ? wave.getInt16(offset, true) : 0);
        let error = 0;
        let energy = 0;
        for (let offset = 44; offset < mixed.byteLength; offset += 2) {
          const value = getSample(mixed, offset);
          energy += value * value;
          error = Math.max(error, Math.abs(value - getSample(left, offset) - getSample(right, offset)));
        }
        if (!(energy > 0)) throw new Error("The mixed impulse response is silent.");
        return error;
      }
      return { a: await render(0, "direct"), b: await render(Math.PI, "direct"), room: await render(0, "room"), spectrum: await spectrum(), mix: await mix() };
    });
    assert.equal(result.a.type, "audio/wav");
    assert.ok(result.a.left > 0 && result.a.right > 0, JSON.stringify(result));
    assert.ok(Math.abs(result.a.left - result.a.right) > 1e-8);
    assert.ok((result.a.left - result.a.right) * (result.b.left - result.b.right) < 0);
    assert.ok(result.room.tail > result.a.tail + 1e-8);
    assert.ok(result.spectrum.low > 0.8 && result.spectrum.low < 1.2);
    assert.ok(result.spectrum.high < 0.1);
    assert.ok(result.mix <= 2);
    console.log("Browser HRTF WAV checks passed", result);
  }
  assert.deepEqual(errors, []);
  console.log(browserName + " interaction and accessibility checks passed:", root);
} catch (error) {
  console.error(`Acoustic browser check failed during ${checkpoint}`);
  if (mainPage && !mainPage.isClosed() && checkpoint === "analytics CSV export") {
    const report = await mainPage.evaluate(() => ({
      visibility: document.visibilityState,
      status: document.querySelector("[data-analysis-export-status]")?.textContent,
      startDisabled: document.querySelector('[data-action="csv"]')?.disabled,
      heldWorkerTerminations: globalThis.heldAnalysisTerminations,
    })).catch(String);
    console.error("Analytics export state", JSON.stringify(report));
  }
  if (mainPage && !mainPage.isClosed() && checkpoint === "final WAV export") {
    try {
      const status = await mainPage.evaluate(() => ({
        visibility: document.visibilityState,
        audioNotice: document.querySelector("[data-audio-status]")?.textContent,
        wavAction: document.querySelector('[data-action="wav"]')?.textContent,
        userActivation: navigator.userActivation?.isActive,
      }));
      console.error("WAV export state", JSON.stringify(status));
    } catch (diagnosticError) {
      console.error("WAV export diagnostics", String(diagnosticError));
    }
  }
  if(browserName==="firefox"&&checkpoint.startsWith("same-origin"))for(const [name,target] of [["main",mainPage],["peer",peerPage]])if(target&&!target.isClosed()){
    try{const view=await target.evaluate(()=>({visibility:document.visibilityState,width:document.querySelector('[data-path="room.width"]')?.value,notice:document.querySelector('[role="status"]')?.textContent}));console.error(name,JSON.stringify({...view,ledger:await readLedger(target)}))}catch(diagnosticError){console.error(name,String(diagnosticError))}
  }
  throw error;
} finally {
  await browser?.close();
  if (firefoxHome && !reusedFirefoxHome) {
    try {
      if (process.platform === "darwin") execFileSync("chmod", ["-RN", firefoxHome]);
      await rm(firefoxHome, { recursive: true, force: true });
    } catch (error) {
      console.error("Firefox isolated home cleanup failed:", firefoxHome, String(error));
    }
  }
  await new Promise((resolve) => server.close(resolve));
}
