const assert = require("node:assert/strict");
const fs = require("node:fs");
const ts = require("typescript");
const [worker, decoder, fixture] = process.argv.slice(2);
function get(file, name) {
  const tree = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const statement = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  return statement.getText(tree).replace(/^export /, "");
}
const text = get(worker, "pumpAsset") + "\n" + get(decoder, "referenceImageBitmapForStage");
const {outputText} = ts.transpileModule(text, {compilerOptions: {target: ts.ScriptTarget.ES2022}});
async function check(scenario) {
  const events = [];
  let current = true;
  const bitmap = {close() { events.push("bitmap-closed"); }};
  const runtime = {
    pollAssetRequest: () => JSON.stringify({available: true, url: "reference.png", referenceImage: true, responseByteCapacity: 32, pageByteCapacity: 8}),
    assetResponseCurrent: () => current, beginReferenceImage: () => 1,
    sealReferenceImage: () => {events.push("image-sealed"); return true;},
    sealAssetResponse: () => {events.push("response-sealed"); return true;},
    abortAssetResponse: () => events.push("response-aborted"),
  };
  const ports = {
    runtime, closed: false, closing: false, failed: false, quarantined: false,
    ASSET_RESPONSE_BYTE_CAPACITY: 32, ASSET_RESPONSE_PAGE_BYTES: 8, ASSET_SEAL_ATTEMPTS: 1,
    assetAbort: undefined, suspensionLedger: {}, lifecycle: 1, MESH_DELIVERY_CATALOG: {},
    setAssetAbort: () => {}, setAssetPumping: () => {}, assetCancellation: {releaseReturned: () => false},
    ownedStep: (_name, run) => run(),
    assertBrowserAssetResponseContinuation: (_controller, check) => {if (!check()) throw new DOMException("retired generation", "AbortError");},
    publishedPageUrl: url => url, meshAssetTransportUrl: url => url,
    retryBrowserAssetResponse: run => run(), streamAssetResponse: async () => [new Uint8Array([137])],
    concatenateReferenceImageSource: chunks => chunks[0],
    referenceImageSourceDimensions: () => ({width: 1, height: 1, orientation: 1, mediaType: "image/png"}),
    referenceImageTargetSize: () => [1, 1], referenceImageSourceDigest: async () => "digest",
    decodeReferenceImage: async () => {if (scenario.fallback) throw Error("worker decode unsupported"); return bitmap;},
    requestPageImageDecode: async () => bitmap,
    monitoredSuspension: async (name, run) => {
      const result = await run();
      if (scenario.retired && ["reference-image-decode", "reference-image-page-decode"].includes(name)) current = false;
      return result;
    },
    streamReferenceImageBitmapRows: async () => events.push("rows-staged"),
    frameTurns: {request: () => events.push("frame-requested")},
    browserAssetFailureDisposition: error => error.name === "AbortError" ? "cancelled" : "fault",
    BrowserAssetTransportFailure: Error, post: () => {}, fault: (_kind, message) => {throw Error(message);},
  };
  const pump = new Function(...Object.keys(ports), outputText + "\nreturn pumpAsset;")(...Object.values(ports));
  await pump();
  assert.deepEqual(events, scenario.events, scenario.name);
  console.log(scenario.name, JSON.stringify(events));
}
(async () => {for (const scenario of JSON.parse(fs.readFileSync(fixture, "utf8"))) await check(scenario);})().catch(error => {console.error(error); process.exitCode = 1;});
