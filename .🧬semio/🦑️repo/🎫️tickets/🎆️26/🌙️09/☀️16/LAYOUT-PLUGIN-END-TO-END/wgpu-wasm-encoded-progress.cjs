const assert = require("node:assert/strict");
const fs = require("node:fs");
const http = require("node:http");
const zlib = require("node:zlib");
const ts = require("typescript");
const [bootPath, assetPath] = process.argv.slice(2);
function extract(path, name) {
  const tree = ts.createSourceFile(path, fs.readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  return tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name)?.getText(tree).replace(/^export /, "");
}
function leb(value) {
  const bytes = [];
  do {
    const next = value % 128;
    value = Math.floor(value / 128);
    bytes.push(next + (value > 0 ? 128 : 0));
  } while (value > 0);
  return bytes;
}
const payload = Buffer.alloc(3 * 1024 * 1024, 42);
const wasm = Buffer.concat([Buffer.from([0,97,115,109,1,0,0,0,0,...leb(payload.length+2),1,120]), payload]);
const gzip = zlib.gzipSync(wasm);
const server = http.createServer((request, response) => {
  const encoded = request.url === "/gzip";
  const bytes = encoded ? gzip : wasm;
  response.writeHead(200, {
    "content-type": "application/wasm",
    "content-encoding": encoded ? "gzip" : "identity",
    "content-length": bytes.length,
  });
  response.end(bytes);
});
const source = [extract(assetPath, "browserAssetDecodedLengthHeader"), extract(bootPath, "compileRendererModule")].filter(Boolean).join("\n");
const {outputText}=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022}});
async function run(origin, kind) {
  const events=[];
  const constants = ["WASM_FETCH_PROGRESS_BUCKETS","WASM_FETCH_PROGRESS_BYTES"];
  const compile = new Function("progress", ...constants,outputText+"\nreturn compileRendererModule;")((stage,fraction)=>events.push({stage,fraction}),50,1024*1024);
  const loaded = await compile(origin+"/"+kind);
  assert.ok(loaded?.module instanceof WebAssembly.Module, kind);
  assert.equal(loaded.byteLength, wasm.length, kind);
  assert.ok(events.length>0, kind);
  for (const {stage,fraction} of events) {
    assert.ok(fraction>=0.06 && fraction<=0.15+Number.EPSILON, stage+"/"+fraction);
    assert.equal(stage.endsWith(" %"), kind==="identity", stage);
  }
  assert.equal(events.at(-1).stage, kind==="identity"?"wasm-compile 100 %":"wasm-compile 3 MiB");
  console.log(kind,events.at(-1).stage,loaded.byteLength);
}
(async()=>{
  await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
  try {const origin="http://127.0.0.1:"+server.address().port;await run(origin,"identity");await run(origin,"gzip");}
  finally {server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
})().catch(error=>{console.error(error);process.exitCode=1;});
