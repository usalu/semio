const assert = require("node:assert/strict");
const fs = require("node:fs");
const http = require("node:http");
const zlib = require("node:zlib");
const ts = require("typescript");
const [owner, fixture] = process.argv.slice(2);
function declaration(file, name) {
  const tree = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const statement = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  return statement.getText(tree).replace(/^export /, "");
}
const policy = require("node:path").resolve(owner, "../../🧩️asset-failure/🟦️.ts");
const workerSource = declaration(policy, "browserAssetDecodedLengthHeader") + "\n" + declaration(owner, "streamAssetResponse");
const source = ts.transpileModule(workerSource, {compilerOptions: {target: ts.ScriptTarget.ES2022}}).outputText;
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const server = http.createServer((request, response) => {
  const scenario = cases.find(entry => request.url === "/" + entry.name);
  const bytes = Buffer.alloc(scenario.decoded, 42);
  const payload = scenario.encoding === "gzip" ? zlib.gzipSync(bytes) : bytes;
  response.writeHead(200, {
    "content-type": "application/octet-stream",
    "content-encoding": scenario.encoding,
    "content-length": payload.length,
  });
  response.end(payload);
});
async function check(scenario, origin) {
  const reservations = [];
  const pages = [];
  const ports = {
    fetch: globalThis.fetch,
    monitoredSuspension: (_label, run) => run(),
    browserAssetNetworkStep: run => run(),
    ownedStep: (_label, run) => run(),
    ASSET_RESPONSE_BYTE_CAPACITY: 512, ASSET_RESPONSE_PAGE_BYTES: 128, ASSET_SEAL_ATTEMPTS: 1,
    runtime: {reserveAssetResponse: n => {reservations.push(n); return true;}, pushAssetResponsePage: bytes => pages.push(bytes)},
    macrotask: async () => {},
    BrowserAssetTransportFailure: Error,
  };
  const asset = new Function(...Object.keys(ports), source + "\nreturn streamAssetResponse;")(...Object.values(ports));
  let failure;
  let received;
  try {
    received = await asset(origin + "/" + scenario.name, true, new AbortController().signal, () => {});
  } catch (error) {
    failure = error.message;
  }
  assert.equal(failure ?? null, scenario.failure, scenario.name);
  assert.deepEqual(reservations, [scenario.reserve], scenario.name);
  assert.ok(pages.reduce((n, page) => n + page.length, 0) <= 512, scenario.name);
  if (!failure) assert.deepEqual(Buffer.concat(received), Buffer.alloc(scenario.decoded, 42), scenario.name);
  console.log(scenario.name, reservations[0], failure ?? scenario.decoded);
}
(async () => {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  try {
    for (const scenario of cases) await check(scenario, "http://127.0.0.1:" + server.address().port);
  } finally {
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
})().catch(error => {console.error(error); process.exitCode = 1;});
