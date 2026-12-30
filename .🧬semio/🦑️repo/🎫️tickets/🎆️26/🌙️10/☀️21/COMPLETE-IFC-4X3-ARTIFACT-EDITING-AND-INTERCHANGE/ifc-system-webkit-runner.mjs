import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";
import assert from "node:assert/strict";
import { PNG } from "pngjs";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [directory, expected, host, output, nativeOutput, mode] = process.argv.slice(2);
assert.ok(directory && expected && host && output);
assert.match(expected, /^[0-9a-f]{64}$/);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
assert.equal(dirname(resolve(output)), resolve(generated), "output must be directly under ticket generated directory");
if (nativeOutput) {
  assert.equal(dirname(resolve(nativeOutput)), resolve(generated), "native download must be directly under ticket generated directory");
  assert.notEqual(resolve(nativeOutput), resolve(output));
  const existing = await lstat(nativeOutput).catch(error=>{ if(error.code!=="ENOENT") throw error; });
  assert.equal(existing,undefined,"Native download destination already exists");
}
const root = resolve(directory);
const sha = value => createHash("sha256").update(value).digest("hex");
const files=await readPinnedStandaloneIfcSite(root,expected);
if (mode === "real") {
  const fixture = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc"));
  assert.equal(sha(fixture), "3a674c18bf1ef2cdf4f0b250cabcc3b16825578fd6414ff8fd71e82bbcda0bbe");
  files.set("proof-real.ifc", fixture);
}
if (mode === "positive") {
  const fixture = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc"));
  assert.equal(sha(fixture), "727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
  files.set("proof-positive.ifc", fixture);
}
if (mode === "quantity") {
  assert.ok(nativeOutput, "quantity proof requires a native download");
  const fixture = await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"));
  assert.equal(sha(fixture), "c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");
  files.set("proof-quantity.ifc", fixture);
}
const types = {
  "index.html": "text/html", "loader.js": "text/javascript", "app.js": "text/javascript", "offline.js": "text/javascript",
  "edition-worker.js": "text/javascript", "wall.ifc": "application/x-ifc", "proof-real.ifc": "application/x-ifc", "proof-positive.ifc": "application/x-ifc", "proof-quantity.ifc": "application/x-ifc",
};
const vector = JSON.parse(await readFile(fileURLToPath(new URL("./ifc-document-name.json", import.meta.url)), "utf8"));
const webkitMemory = 768;
let originCut=false,offlineRequests=0,slowEntry=0;
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  if(mode==="offline"&&request.method==="POST"&&path==="/proof-evict"&&process.env.IFC_WEBKIT_OFFLINE_EVICT_INDEX==="1"){
    slowEntry=3100;response.writeHead(204).end();return;
  }
  if(slowEntry&&path==="/"){const delay=slowEntry;slowEntry=0;await Bun.sleep(delay);}
  if(mode==="offline"&&request.method==="POST"&&path==="/proof-offline"&&!originCut){originCut=true;response.writeHead(204).end();return;}
  if(originCut){++offlineRequests;response.writeHead(503,{"cache-control":"no-store"}).end();return;}
  if(mode==="capability"&&path==="/proof-native-capability.js"){
    response.writeHead(200,{"content-type":"text/javascript","cache-control":"no-store"}).end('postMessage({suspending:typeof WebAssembly.Suspending==="function",promising:typeof WebAssembly.promising==="function"})');
    return;
  }
  if (path === "/proof-case.json") {
    response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(vector));
    return;
  }
  const name = path === "/" ? "index.html" : path.slice(1);
  const body = files.get(name);
  const type = types[name] ?? (name.startsWith("ifc-chunk-") && name.endsWith(".js") ? "text/javascript" : undefined);
  if (!body || !type) { response.writeHead(404).end(); return; }
  response.writeHead(200, { "content-type": type, ...(mode==="offline"?{"cache-control":"no-store"}:{}) }).end(body);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
let child;
let timedOut = false;
let timeout;
let escalation;
try {
  const probe = fileURLToPath(new URL(mode === "capability" ? "./ifc-system-webkit-capability-probe.js" : mode === "offline" ? "./ifc-system-webkit-offline-probe.js" : mode === "png" ? "./ifc-preview-png-webkit-probe.js" : mode === "positive" ? "./ifc-system-webkit-positive-probe.js" : mode === "real" ? "./ifc-system-webkit-real-probe.js" : mode === "quantity" ? "./ifc-system-webkit-quantity-probe.js" : "./ifc-system-webkit-probe.js", import.meta.url));
  const application=new URL("http://127.0.0.1:"+server.address().port+"/");
  if(mode==="offline"&&process.env.IFC_WEBKIT_OFFLINE_RESELECT==="1")application.searchParams.set("allow-language-reselection","1");
  if(mode==="offline"&&process.env.IFC_WEBKIT_OFFLINE_EVICT_INDEX==="1")application.searchParams.set("evict-index","1");
  child = spawn("repo", ["--language=en", "capacity", "run", `--memory=${webkitMemory}`, "--", resolve(host),
    application.href, probe, ...(nativeOutput?[resolve(nativeOutput)]:[])], { stdio: ["ignore", "pipe", "pipe"] });
  const cancel = () => {
    if (timedOut) return;
    timedOut = true;
    child.kill("SIGINT");
    escalation = setTimeout(() => child.kill("SIGKILL"), 5000);
  };
  let admissionTail = "";
  child.stderr.setEncoding("utf8");
  child.stderr.on("data", chunk => {
    process.stderr.write(chunk);
    if (timeout) return;
    admissionTail += chunk;
    if (admissionTail.includes(`[capacity] admitted command: 1 job(s), ${webkitMemory} MB reserved`)) {
      timeout = setTimeout(cancel, mode === "png" || mode === "positive" ? 300000 : 120000);
      admissionTail = "";
    } else admissionTail = admissionTail.slice(-128);
  });
  let bytes = "";
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", chunk => {
    bytes += chunk;
    if (bytes.length > 8000000) cancel();
  });
  const [code] = await once(child, "close");
  assert.equal(timedOut, false, "WK process exceeded its bound");
  assert.equal(code, 0);
  const line = bytes.split(/\r?\n/).find(value => value.startsWith("{") && value.includes("\"ok\""));
  assert.ok(line, "missing WK receipt");
  const receipt = JSON.parse(line);
  assert.equal(receipt.ok, true, receipt.error);
  if(mode==="capability"){
    assert.match(receipt.engine,/AppleWebKit/);
    assert.equal(typeof receipt.jspi?.suspending,"boolean");
    assert.equal(typeof receipt.jspi?.promising,"boolean");
    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,moduleWorker:true,jspi:receipt.jspi});
    await writeFile(resolve(output),proof+"\n",{flag:"wx"});
    console.log(proof);
  } else if (mode === "offline") {
    assert.match(receipt.engine,/AppleWebKit/);
    const original=files.get("wall.ifc");
    assert.equal(receipt.original,sha(original));
    assert.equal(receipt.undone,receipt.original);
    assert.equal(receipt.restored,receipt.edited);
    assert.notEqual(receipt.edited,receipt.original);
    assert.ok(offlineRequests>0);
    const eviction=process.env.IFC_WEBKIT_OFFLINE_EVICT_INDEX==="1";
    if(eviction)assert.equal(receipt.entryHash,sha(files.get("index.html")));
    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,exactHistory:true,offlineRequests,edited:receipt.edited,detectedLanguage:receipt.detectedLanguage,entryRecovered:eviction});
    await writeFile(resolve(output),proof+"\n",{flag:"wx"});
    console.log(proof);
  } else if (mode === "png") {
    assert.match(receipt.engine, /AppleWebKit/);
    const data = Buffer.from(receipt.png, "base64");
    const image = PNG.sync.read(data);
    assert.deepEqual([image.width,image.height],[receipt.width,receipt.height]);
    assert.equal(sha(image.data),receipt.rgba,"PNG RGBA differs from the viewport");
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),data);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    await writeFile(resolve(output),data,{flag:"wx"});
    console.log(JSON.stringify({manifest:expected,engine:receipt.engine,width:image.width,height:image.height,pngSha256:sha(data),rgba:receipt.rgba,nativeDownload:true}));
  } else if (mode === "quantity") {
    assert.match(receipt.engine, /AppleWebKit/);
    const original = files.get("proof-quantity.ifc");
    const area = Buffer.from(original.toString().replace("#55=IFCQUANTITYAREA('NetArea',$,$,25.749999999991743);", "#55=IFCQUANTITYAREA('NetArea',$,$,3.E1);"));
    const both = Buffer.from(area.toString().replace("#53=IFCQUANTITYVOLUME('NetVolume',$,$,6.437500000000378);", "#53=IFCQUANTITYVOLUME('NetVolume',$,$,75.E-1);"));
    assert.notDeepEqual(area, original);
    assert.notDeepEqual(both, area);
    assert.deepEqual(receipt.history, [area, both, area, original, area, both, both].map(sha));
    assert.equal(receipt.ifc, both.toString());
    assert.equal(receipt.rasterUnchanged, true);
    assert.equal(receipt.nativeDownload, true);
    assert.deepEqual(await readFile(nativeOutput), both);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))), expected);
    await writeFile(resolve(output), both, {flag:"wx"});
    console.log(JSON.stringify({manifest:expected, engine:receipt.engine, quantities:[55,53], exactHistory:true, sha256:sha(both), nativeDownload:true, rasterUnchanged:true}));
  } else if (mode === "real" || mode === "positive") {
    const positive = mode === "positive";
    assert.equal(receipt.entity, positive ? "246" : "16976");
    assert.match(receipt.engine, /AppleWebKit/);
    const baseline = files.get(positive ? "proof-positive.ifc" : "proof-real.ifc").toString("utf8");
    const updated = positive
      ? baseline.replace(/^#317=.*$/mu, line => line.replace("IFCPOSITIVELENGTHMEASURE(914.4)", "IFCPOSITIVELENGTHMEASURE(9144000000000000001.E-16)"))
      : baseline.replace(/^#25317=.*$/mu, line => line.replace("IFCREAL(90.)", "IFCREAL(91.)"));
    assert.notEqual(updated, baseline);
    assert.equal(receipt.ifc, updated);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))), expected);
    assert.equal(receipt.nativeDownload, true);
    assert.deepEqual(await readFile(nativeOutput), Buffer.from(updated));
    await writeFile(resolve(output), updated, {flag:"wx"});
    console.log(JSON.stringify({manifest:expected, engine:receipt.engine, property:positive ? 317 : 25317, sha256:sha(updated), nativeDownload:true}));
  } else {
  assert.equal(receipt.entity, "16");
  assert.match(receipt.engine, /AppleWebKit/);
  assert.ok(receipt.pixels > 100, "preview has no drawn geometry");
  const baseline = files.get("wall.ifc").toString("utf8");
  const rows = baseline.split(/(?<=\n)/);
  const index = rows.findIndex(row => row.trimStart().startsWith("#16="));
  assert.ok(index >= 0 && rows[index].includes(vector.geometryName));
  rows[index] = rows[index].replace(vector.geometryName, vector.geometryEdit);
  assert.equal(receipt.ifc, rows.join(""), "unexpected exported STEP changes");
  assert.equal(sha(await readFile(join(root, ".ifc-poc.json"))), expected);
  if (nativeOutput) {
    assert.equal(receipt.nativeDownload, true);
    assert.deepEqual(await readFile(nativeOutput), Buffer.from(receipt.ifc));
  }
  await writeFile(resolve(output), receipt.ifc, { flag: "wx" });
  console.log(JSON.stringify({ manifest: expected, engine: receipt.engine, pixels: receipt.pixels,
    exportBytes: Buffer.byteLength(receipt.ifc), exportSha256: sha(receipt.ifc), nativeDownload: receipt.nativeDownload === true }));
  }
} finally {
  clearTimeout(timeout);
  clearTimeout(escalation);
  if (child && child.exitCode === null && child.signalCode === null) child.kill("SIGINT");
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
}
