/** 🧪 Exercises the actual staging command on isolated exporter fixtures. */
import {strict as assert} from "node:assert";
import {spawn, spawnSync} from "node:child_process";
import {cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, truncateSync, writeFileSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import {JSDOM} from "jsdom";
import {exportStaticSite, staticSiteSelection} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import law from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {pagesPayloadFiles, pagesPayloadSize} from "./pages-payload.ts";
import upgradeLaw from "./upgrade-acceptance-law.json";
import retainedLaw from "./retained-release-law.json";
import payloadLaw from "./pages-payload.json";
import scenarioInventory from "../acceptance/scenario-inventory.json" with {type: "json"};

const generated = resolve(import.meta.dirname, "../🗑️generated");
mkdirSync(generated, {recursive: true});
const root = mkdtempSync(join(generated, "stage-"));
const dist = join(root, "dist"), site = join(root, "site"), candidate = join(root, "candidate"), source = join(root, "source"), component = join(root, "component");
const write = (base: string, name: string, data: string | Buffer) => {const path = join(base, name); mkdirSync(dirname(path), {recursive: true}); writeFileSync(path, data);};
const snapshot = (base: string): Record<string, string> => {
  const visit = (dir: string): string[] => readdirSync(dir, {withFileTypes: true}).flatMap(entry => entry.isDirectory() ? visit(join(dir, entry.name)) : [join(dir, entry.name)]);
  return Object.fromEntries(visit(base).sort().map(path => [relative(base, path), Buffer.from(sha256(readFileSync(path))).toString("hex")]));
};
const selection = staticSiteSelection("energy"), descriptor = JSON.stringify({
  manifest: {pluginId: selection.variant, apps: [{id: selection.editor, role: "editor",
    commands: selection.requiredActions.map(id => ({id})),
    actions: [{id: "RemoveOutputVariable", args: [
      {id: "name", required: true, schema: {kind: "string"}},
      {id: "key", required: true, schema: {kind: "string"}},
      {id: "reportingFrequency", required: true, schema: {kind: "string",
        options: ["Timestep", "Hourly", "Daily", "Monthly", "RunPeriod"].map(value => ({value}))}},
    ]}],
  }]},
  executionProtocol: {appChannelVersion: 26},
});
const descriptorName = "🔌️plugin-modules/energy/🔣️.json", channelName = "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
const packName = "🛂️.descriptor.semio", pack = Buffer.from(law.descriptor.packCases[0]!.source!, "base64");
const acceptance = join(root, "accepted.json"), upgrade = join(root, "upgrade.json");
const run = (destination = site) => spawnSync(process.execPath, [join(import.meta.dirname, "stage-release.ts"), destination, candidate, source, acceptance, upgrade, component], {encoding: "utf8"});
try {
  for (const [name, data] of Object.entries(law.distribution)) write(dist, name, data);
  write(dist, descriptorName, descriptor);
  write(component, "🔣️.json", descriptor);
  write(dist, join(dirname(descriptorName), packName), pack);
  write(component, packName, pack);
  write(source, channelName, law.channel.constant);
  await exportStaticSite(dist, site, "energy", [], undefined, [], source, [component]);
  write(site, ".git/config", "fake git custody");
  const old = snapshot(site), oldTrees = JSON.parse(readFileSync(join(site, "release.json"), "utf8")).trees as string[];
  write(dist, "🧶️bundles/app.js", "export const a = 2;\n");
  write(dist, "🔌️plugin-modules/🧵️shard/x.wasm", "next shard");
  await exportStaticSite(dist, candidate, "energy", [], site, [], source, [component]);
  const stable = ["storage-worker.js", "release.json", "404.html", "index.html", "CNAME", ".nojekyll"];
  const candidateHashes = snapshot(candidate);
  const reject = (reason: string) => {const result = run(); assert.notEqual(result.status, 0, reason); assert.match(result.stderr, new RegExp(reason)); assert.deepEqual(snapshot(site), old);};
  reject("Missing Energy browser acceptance receipt");
  const receiptFiles = (hashes: Record<string, string>) => Object.fromEntries(stable.filter(name => name !== "CNAME").map(name => [name, hashes[name]]));
  const gateReceipt = {version: 38, scenarios: scenarioInventory.map(({id}) => id),
    checks: scenarioInventory.flatMap(({id, requiredChecks}) => (requiredChecks ?? []).map(check => [id, check])), passed: ["first", "suite", "deferredWeather", "portableWeather", "centralAir", "timings", "matrix", "accessibility", "mobileCamera", "windowShade", "fileDrop", "offline", "resume"], files: receiptFiles(candidateHashes)};
  writeFileSync(acceptance, JSON.stringify({...gateReceipt, version: 37}));
  reject("Energy browser acceptance does not match the candidate");
  writeFileSync(acceptance, JSON.stringify({...gateReceipt, passed: ["suite"]}));
  reject("Energy browser acceptance does not match the candidate");
  for (const required of ["deferredWeather", "portableWeather", "centralAir", "timings", "mobileCamera", "windowShade"]) {
    writeFileSync(acceptance, JSON.stringify({...gateReceipt, passed: gateReceipt.passed.filter(gate => gate !== required)}));
    reject("Energy browser acceptance does not match the candidate");
  }
  for (const scenarios of [undefined, gateReceipt.scenarios.slice(0, -1), gateReceipt.scenarios.map(id => id === "visibility" ? "boot" : id)]) {
    writeFileSync(acceptance, JSON.stringify({...gateReceipt, scenarios}));
    reject("Energy browser acceptance does not match the candidate");
  }
  writeFileSync(acceptance, JSON.stringify({...gateReceipt, checks: gateReceipt.checks.slice(1)}));
  reject("Energy browser acceptance does not match the candidate");
  writeFileSync(acceptance, JSON.stringify(gateReceipt));
  reject(upgradeLaw.missing);
  const upgradeReceipt = {version: 2, locale: "en", previous: receiptFiles(old), candidate: receiptFiles(candidateHashes)};
  for (const change of upgradeLaw.cases) {
    writeFileSync(upgrade, JSON.stringify({...upgradeReceipt, ...change}));
    reject(upgradeLaw.mismatch);
  }
  writeFileSync(upgrade, JSON.stringify(upgradeReceipt));
  const indirect = join(candidate, payloadLaw.indirect.entry);
  symlinkSync(dist, indirect, "junction");
  try {reject(payloadLaw.indirect.refusal);}
  finally {rmSync(indirect, {force: true});}
  const {bytes, limit} = pagesPayloadSize(pagesPayloadFiles(site));
  const padding: string[] = [];
  try {
    let remaining = limit - bytes - 1;
    while (remaining > 0) {
      const path = join(site, `retained-${padding.length}.bin`), size = Math.min(remaining, 80_000_000);
      writeFileSync(path, "");
      padding.push(path);
      truncateSync(path, size);
      remaining -= size;
    }
    const result = run();
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /The Pages checkout would contain \d+ bytes\. The static-site size limit is /u);
  } finally { for (const path of padding) rmSync(path); }
  assert.deepEqual(snapshot(site), old);
  const entryTree = (JSON.parse(readFileSync(join(candidate, "release.json"), "utf8")).trees as string[]).find(tree => tree.startsWith("/🧶️bundles."))!;
  const entry = join(candidate, entryTree.slice(1), "app.js"), original = readFileSync(entry);
  writeFileSync(entry, "tampered\n");
  reject("release tree digest mismatch");
  writeFileSync(entry, original);
  const worker = join(candidate, "storage-worker.js"), validWorker = readFileSync(worker);
  writeFileSync(worker, "globalThis.workerLocation = import.meta.url;\n");
  reject("storage-worker.js is not a valid classic script");
  writeFileSync(worker, validWorker);
  writeFileSync(worker, Buffer.concat([validWorker, Buffer.from("\n")]));
  reject("Energy browser acceptance does not match the candidate");
  writeFileSync(worker, validWorker);
  write(component, "🔣️.json", descriptor + "\n");
  reject("not the component.s own");
  write(component, "🔣️.json", descriptor);
  rmSync(join(component, packName));
  reject("missing component Pack descriptor");
  write(component, packName, pack);
  write(source, channelName, "export const APP_CHANNEL_VERSION = 27;\n");
  reject("speaks app channel");
  write(source, channelName, law.channel.constant);
  const pluginTree = (JSON.parse(readFileSync(join(candidate, "release.json"), "utf8")).trees as string[])
    .find(tree => tree.startsWith("/🔌️plugin-modules.") && !oldTrees.includes(tree));
  assert.ok(pluginTree);
  const collidingTree = join(site, pluginTree.slice(1, -1));
  write(collidingTree, "unrelated.txt", "preexisting destination bytes");
  const beforeFailedStage = snapshot(site);
  try {
    const collision = run();
    assert.notEqual(collision.status, 0);
    assert.match(collision.stderr, /release tree digest mismatch/u);
    assert.deepEqual(snapshot(site), beforeFailedStage);
  } finally { rmSync(collidingTree, {recursive: true, force: true}); }
  const oldBundle = oldTrees.find(tree => tree.startsWith("/🧶️bundles."));
  assert.ok(oldBundle);
  const retainedEntry = join(candidate, oldBundle.slice(1), "app.js");
  assert.equal(readFileSync(retainedEntry, "utf8"), retainedLaw.original);
  const extra = join(dirname(retainedEntry), "extra.js");
  for (const change of retainedLaw.changes) {
    if (change.kind === "replace") writeFileSync(retainedEntry, change.bytes);
    if (change.kind === "remove") rmSync(retainedEntry);
    if (change.kind === "add") writeFileSync(extra, change.bytes);
    if (change.kind === "directory") { rmSync(retainedEntry); mkdirSync(retainedEntry); }
    try {
      assert.notDeepEqual(snapshot(candidate), candidateHashes, change.kind);
      reject(retainedLaw.mismatch);
    } finally {
      rmSync(extra, {force: true});
      rmSync(retainedEntry, {recursive: true, force: true});
      writeFileSync(retainedEntry, retainedLaw.original);
    }
  }
  const normal = join(root, "normal"), alias = join(root, "alias");
  cpSync(site, normal, {recursive: true});
  symlinkSync(normal, alias, "junction");
  const initial = run(normal);
  assert.equal(initial.status, 0, initial.stderr);
  assert.match(initial.stdout, /Staged .* verified immutable trees/u);
  const normalAfter = snapshot(normal);
  const normalRetry = run(alias);
  assert.equal(normalRetry.status, 0, normalRetry.stderr);
  assert.match(normalRetry.stdout, /Pages release already installed/u);
  assert.deepEqual(snapshot(normal), normalAfter);
  assert.equal(normalAfter[".git/config"], old[".git/config"]);
  const stagedChild = spawn(process.execPath, [join(import.meta.dirname, "stage-release-crash-child.ts"), site, candidate, source, acceptance, upgrade, component], {stdio:["ignore","pipe","pipe"]});
  const exit = new Promise<{signal:NodeJS.Signals|null;code:number|null}>(done=>stagedChild.on("exit",(code,signal)=>done({code,signal})));
  await new Promise<void>((done,fail)=>{let text="",errors="";const timer=setTimeout(()=>fail(Error("committed checkpoint timed out "+errors)),15000);stagedChild.stdout!.on("data",chunk=>{text+=String(chunk);if(text.includes("CHECKPOINT committed")){clearTimeout(timer);done();}});stagedChild.stderr!.on("data",chunk=>errors+=String(chunk));stagedChild.on("exit",code=>{if(!text.includes("CHECKPOINT committed")){clearTimeout(timer);fail(Error("stager exited "+code+" "+errors));}});});
  stagedChild.kill("SIGKILL");assert.equal((await exit).signal,"SIGKILL");
  const committed = snapshot(site);
  writeFileSync(upgrade, JSON.stringify({...upgradeReceipt, previous:{...upgradeReceipt.previous,"index.html":"0".repeat(64)}}));
  const forged = run();assert.notEqual(forged.status,0);assert.match(forged.stderr,/Energy open-tab upgrade does not match/u);assert.deepEqual(snapshot(site),committed);
  writeFileSync(upgrade, JSON.stringify(upgradeReceipt));
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /Pages release already installed/u);
  const after = snapshot(site);
  for (const name of stable) assert.equal(after[name], candidateHashes[name], name);
  assert.equal(after[".git/config"], old[".git/config"]);
  assert.deepEqual(normalAfter, after);
  for (const name of ["CNAME", ".nojekyll"]) assert.equal(after[name], old[name], name);
  for (const [name, hash] of Object.entries(old)) if (oldTrees.some(tree => name.startsWith(tree.slice(1)))) assert.equal(after[name], hash, name);
  for (const [name, hash] of Object.entries(candidateHashes)) assert.equal(after[name], hash, name);
  const {window} = new JSDOM(readFileSync(join(site, "index.html"), "utf8"));
  try {assert.equal(new URL(window.document.querySelector('meta[property="og:image"]')!.getAttribute("content")!).host, selection.host);} finally {window.close();}
  writeFileSync(upgrade, JSON.stringify({...upgradeReceipt, previous: {...upgradeReceipt.previous, "index.html": "0".repeat(64)}}));
  const forgedRepeat = run();
  assert.notEqual(forgedRepeat.status, 0);
  assert.match(forgedRepeat.stderr, /Energy open-tab upgrade does not match/u);
  assert.deepEqual(snapshot(site), after);
  writeFileSync(upgrade, JSON.stringify(upgradeReceipt));
  const repeat = run();
  assert.equal(repeat.status, 0, repeat.stderr);
  assert.match(repeat.stdout, /Pages release already installed/u);
  assert.deepEqual(snapshot(site), after);
  console.log("PASS: browser receipt, committed retry, forged receipt, idempotent retry, tamper, retained trees, stable bytes, and JSDOM host");
} finally {rmSync(root, {recursive: true, force: true});}
