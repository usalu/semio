import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { dirname, isAbsolute, resolve } from "node:path";

export function installHeaderObserver(cancelOnProgress) {
  const status = document.querySelector("#status"), cancel = document.querySelector("#cancel");
  if (!status || !cancel) throw Error("missing status or cancel control");
  const evidence = { progress: [], cancel: null };
  const observer = new MutationObserver(() => {
    const text = status.textContent || "";
    if (!/^(Reading IFC header|Checking IFC header)(?:\s|$)/u.test(text)) return;
    if (evidence.progress.length < 20) evidence.progress.push(text);
    if (cancelOnProgress && !evidence.cancel && !cancel.disabled && cancel.getClientRects().length) {
      evidence.cancel = { phase: text, enabled: true };
      cancel.click();
    }
  });
  observer.observe(status, { childList: true, characterData: true, subtree: true });
  window.__ifcHeaderProbe = { evidence, stop: () => observer.disconnect() };
  return true;
}

export async function checkHeaderProbe({ baseline, baselineBytes, baselineSha, context, command, evaluate, until, set, click, origin, downloadEvents, downloads, pause }) {
  const path = process.env.IFC_HEADER_PROBE_INPUT, expected = process.env.IFC_HEADER_PROBE_SHA256;
  assert.ok(path && isAbsolute(path) && /^[a-f0-9]{64}$/u.test(expected ?? ""), "absolute IFC_HEADER_PROBE_INPUT and IFC_HEADER_PROBE_SHA256 required");
  const longPath = await realpath(resolve(path)), longBytes = await readFile(longPath);
  const digest = bytes => createHash("sha256").update(bytes).digest("hex");
  assert.equal(digest(longBytes), expected, "long-header fixture pin");
  assert.notEqual(expected, baselineSha, "replacement must differ from baseline");
  assert.equal(digest(await readFile(baseline)), baselineSha, "baseline fixture pin");
  const load = async file => {
    const target = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
    assert.equal(target.nodes.length, 1);
    await command("input.setFiles", { context, element: { sharedId: target.nodes[0].sharedId }, files: [file] });
  };
  const arm = cancel => evaluate("(" + installHeaderObserver.toString() + ")(" + JSON.stringify(cancel) + ")");
  const evidence = async () => JSON.parse(await evaluate('JSON.stringify(window.__ifcHeaderProbe.evidence)'));
  const stop = () => evaluate("window.__ifcHeaderProbe.stop(); true");
  const ready = () => until('!document.querySelector("#entity").disabled && document.querySelector("#entity").options.length > 0 && document.querySelector("#cancel").disabled');
  const download = async expectedBytes => {
    const start = downloadEvents.length, prior = new Set(await readdir(downloads));
    await click("export");
    let completed;
    for (let i = 0; i < 150 && !completed; i++) {
      const began = downloadEvents.slice(start).find(event => event.method === "browsingContext.downloadWillBegin" && event.params.context === context);
      if (began) completed = downloadEvents.slice(start).find(event => event.method === "browsingContext.downloadEnd" && event.params.context === context && event.params.download === began.params.download);
      if (!completed) await pause(100);
    }
    assert.equal(completed?.params.status, "complete", "correlated Firefox download");
    const names = (await readdir(downloads)).filter(name => !prior.has(name));
    assert.equal(names.length, 1, "exactly one new download");
    const output = resolve(downloads, names[0]);
    assert.ok((await lstat(output)).isFile());
    assert.equal(dirname(await realpath(output)), await realpath(downloads));
    if (completed.params.filepath) assert.equal(await realpath(completed.params.filepath), await realpath(output));
    assert.deepEqual(await readFile(output), expectedBytes);
  };
  await command("browsingContext.navigate", { context, url: origin, wait: "complete" });
  await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
  await set("language", "en");
  await until('document.querySelector("#file")?.getClientRects().length > 0 && !document.querySelector("#loader-status")?.textContent && typeof document.querySelector("#file")?.onchange === "function"');
  await load(baseline);
  await ready();
  await download(baselineBytes);
  await arm(false);
  await load(longPath);
  await ready();
  const first = await evidence();
  await stop();
  await download(longBytes);
  await load(baseline);
  await ready();
  await arm(true);
  await load(longPath);
  await until('window.__ifcHeaderProbe.evidence.cancel !== null || document.querySelector("#cancel").disabled');
  const cancellation = await evidence();
  await stop();
  let cancellationResult = "inconclusive";
  if (cancellation.cancel) {
    await until('document.querySelector("#status").textContent === "Cancelled"');
    await pause(2000);
    assert.equal(await evaluate('document.querySelector("#status").textContent'), "Cancelled", "late completion changed status");
    await download(baselineBytes);
    cancellationResult = "cancelled-during-observed-header";
  } else {
    await ready();
    await load(baseline);
    await ready();
    await download(baselineBytes);
  }
  await load(longPath);
  await ready();
  await download(longBytes);
  assert.equal(digest(await readFile(longPath)), expected, "long-header fixture changed");
  return { firstProgress: first.progress, firstProgressResult: first.progress.length ? "observed" : "inconclusive", cancellation: cancellationResult, cancellationEvidence: cancellation, baselineSha256: baselineSha, longHeaderSha256: expected, reopenBytesVerified: true };
}
