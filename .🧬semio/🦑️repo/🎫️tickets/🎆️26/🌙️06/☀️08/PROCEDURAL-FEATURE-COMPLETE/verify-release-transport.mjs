import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const LISTING = "🔣️site.json";
const SHARD = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
const hex = /^[a-f0-9]{64}$/u;
const safe = path => typeof path === "string" && path.length > 0 && !path.includes("\\") && !path.includes("\0") && !path.includes("#") && !path.startsWith("/") && path.split("/").every(part => part && part !== "." && part !== ".." && part.toLowerCase() !== ".git");
const sorted = rows => [...rows].sort((a,b) => a < b ? -1 : a > b ? 1 : 0);
const address = (root, path) => { assert(safe(path), `Unsafe path: ${path}`); const file=resolve(root,...path.split("/")); assert(file.startsWith(root+sep), `Outside root: ${path}`); return file; };

async function inventory(root, prefix = "") {
  const paths=[];
  for (const name of await readdir(join(root,prefix))) {
    const path=prefix ? prefix+"/"+name : name;
    assert(safe(path), `Unsafe inventory path: ${path}`);
    const info=await lstat(address(root,path));
    assert(!info.isSymbolicLink(), `Symlink refused: ${path}`);
    if(info.isDirectory()) paths.push(...await inventory(root,path));
    else { assert(info.isFile(), `Non-regular file: ${path}`); paths.push(path); }
  }
  return sorted(paths);
}
async function digestFile(root,path) {
  const file=address(root,path), before=await lstat(file);
  assert(before.isFile() && !before.isSymbolicLink(), `Non-regular file: ${path}`);
  const hash=createHash("sha256"); let bytes=0;
  for await (const chunk of createReadStream(file,{highWaterMark:1024*1024})) { hash.update(chunk); bytes+=chunk.length; }
  const after=await lstat(file);
  assert(after.isFile() && !after.isSymbolicLink() && before.dev===after.dev && before.ino===after.ino && before.size===after.size && before.mtimeMs===after.mtimeMs && before.ctimeMs===after.ctimeMs && bytes===after.size, `File changed: ${path}`);
  return {bytes,sha256:hash.digest("hex")};
}
const small = async (root,path) => { const info=await lstat(address(root,path)); assert(info.isFile()&&!info.isSymbolicLink()&&info.size<=8*1024*1024,`Invalid small file: ${path}`); return readFile(address(root,path)); };
const sha = value => createHash("sha256").update(value).digest("hex");

export async function verifyReleasePackage({site,channel,roster,bridgeSource,shardSource}) {
  const root=await realpath(resolve(site)), listingBytes=await small(root,LISTING), listing=JSON.parse(listingBytes);
  assert.equal(listing.schemaVersion,1); assert.notEqual(listing.trial,true,"Trial is not a release");
  assert(Number.isSafeInteger(channel)&&channel>0); assert.equal(listing.appChannel,channel,"Captured channel");
  assert(Array.isArray(roster)&&roster.length>0&&new Set(roster).size===roster.length);
  assert(Array.isArray(listing.components)&&Array.isArray(listing.files));
  const ids=listing.components.map(row=>row.id); assert.deepEqual(sorted(ids),sorted(roster),"Captured roster");
  const dirs=new Set(), files=new Map();
  for(const row of listing.components) { assert(typeof row.id==="string"&&row.id&&safe(row.directory)&&!dirs.has(row.directory),`Unsafe or duplicate component: ${row.id}`); dirs.add(row.directory); }
  for(const left of dirs) for(const right of dirs) if(left!==right) assert(!right.startsWith(left+"/"), "Nested component directories refused");
  for(const row of listing.files) { assert(safe(row.path)&&row.path!==LISTING&&!files.has(row.path)&&Number.isSafeInteger(row.bytes)&&row.bytes>=0,`Invalid inventory: ${row.path}`); files.set(row.path,row.bytes); }
  assert.deepEqual(await inventory(root),sorted([LISTING,...files.keys()]),"Exact inventory");
  const expectedBridges=sorted([...dirs].map(directory=>directory+"/🌉️bridge.js"));
  assert.deepEqual(sorted([...files.keys()].filter(path=>path.endsWith("/🌉️bridge.js"))),expectedBridges,"All bridges must belong to listed components");
  assert.deepEqual([...files.keys()].filter(path=>path.endsWith("/🟨️shard-worker.js")),[SHARD],"Exact shard worker");
  const aggregate=createHash("sha256"), observations=new Map();
  for(const path of sorted(files.keys())) { const observed=await digestFile(root,path); assert.equal(observed.bytes,files.get(path),`Size: ${path}`); observations.set(path,observed); aggregate.update(`${path}\0${observed.sha256}\n`); }
  const build=aggregate.digest("hex").slice(0,16); assert.equal(listing.build,build,"Site build identity");
  for(const {id,directory} of listing.components) {
    const descriptorPath=`${directory}/🔣️.json`, bridgePath=`${directory}/🌉️bridge.js`;
    assert(files.has(descriptorPath)&&files.has(bridgePath),`Missing component files: ${id}`);
    const descriptorBytes=await small(root,descriptorPath); assert.equal(sha(descriptorBytes),observations.get(descriptorPath).sha256,"Descriptor changed");
    const descriptor=JSON.parse(descriptorBytes); assert.equal(descriptor.executionProtocol?.appChannelVersion,channel,`Descriptor channel: ${id}`);
    const factories=[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")&&path.endsWith("_component.js"));
    assert.equal(factories.length,1,`Component factory: ${id}`);
    assert([...files.keys()].some(path=>path.startsWith(directory+"/")&&/\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(path)),`Missing core: ${id}`);
    const name=factories[0].slice(directory.length+1,-3);
    const actualBridge=await small(root,bridgePath); assert.equal(sha(actualBridge),observations.get(bridgePath).sha256,"Bridge changed");
    assert.equal(sha(actualBridge),sha(bridgeSource(name)),`Captured bridge: ${id}`);
  }
  assert(files.has(SHARD),"Unlisted shard worker"); const worker=await small(root,SHARD); assert.equal(sha(worker),observations.get(SHARD).sha256,"Shard changed"); assert.equal(sha(worker),sha(shardSource()),"Captured shard");
  assert.deepEqual(await inventory(root),sorted([LISTING,...files.keys()]),"Inventory changed");
  assert.equal(sha(await small(root,LISTING)),sha(listingBytes),"Listing changed");
  return {build,channel,roster:sorted(roster),listingSha256:sha(listingBytes),files:Object.fromEntries(observations)};
}

export async function compareReleaseDestination(site,destination,verified) {
  const source=await realpath(resolve(site)), target=await realpath(resolve(destination));
  const expected=sorted([LISTING,...Object.keys(verified.files)]);
  assert.deepEqual(await inventory(target),expected,"Destination inventory");
  assert.equal(sha(await small(source,LISTING)),verified.listingSha256,"Source listing changed");
  assert.equal(sha(await small(target,LISTING)),verified.listingSha256,"Destination listing bytes");
  for(const path of Object.keys(verified.files)) {
    const [a,b]=await Promise.all([digestFile(source,path),digestFile(target,path)]);
    assert.deepEqual(a,verified.files[path],`Source changed: ${path}`);
    assert.deepEqual(b,a,`Destination differs: ${path}`);
  }
}

async function main() {
  const [site,capture,digest,destination,...extra]=process.argv.slice(2);
  assert(site&&capture&&hex.test(digest??"")&&extra.length===0,"Pass site, managed capture root, full owner digest and optional local destination.");
  const workspace=process.cwd(), signal=new AbortController().signal;
  const checkout=await import(pathToFileURL(join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
  console.error("Verifying and holding the full captured source; this can take time.");
  const result=await checkout.withVerifiedCheckoutSnapshotV1({workspace,digest,signal,immutableFiles:true},async held=>{
    console.error("Captured source verified; checking release transport.");
    assert.equal(await realpath(resolve(capture)),held.physicalRoot,"Capture root differs from owner");
    const at = p => import(pathToFileURL(join(held.root,p)).href);
    const siteScript="🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts";
    const contract="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/⚖️judged-contract/🟦️.ts";
    const material="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/";
    const bridge=material+"🌉️component-bridge-source/🟦️.ts", shard=material+"🧵️shard-worker-source/🟦️.ts";
    const checker="🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔎️check/🟦️.ts";
    await held.requireFiles([siteScript,contract,bridge,shard,checker]);
    const [siteModule,contractModule,bridgeModule,shardModule,checkModule]=await Promise.all([at(siteScript),at(contract),at(bridge),at(shard),at(checker)]);
    const roster=siteModule.proceduralSiteComponentIdsV1(held.root), channel=contractModule.descriptorAppChannelVersionV1(contractModule.descriptorContractOfV1(held.root,workspace));
    const verified=await verifyReleasePackage({site,channel,roster,bridgeSource:bridgeModule.pluginComponentBridgeSource,shardSource:shardModule.shardWorkerSource});
    const findings=await checkModule.checkSite(resolve(site),undefined,{strictInventory:true});
    const fatal=findings.filter(finding=>!checkModule.SITE_WARNINGS.has(finding.kind));
    assert.equal(fatal.length,0,`Captured site checker: ${JSON.stringify(fatal)}`);
    if(destination) await compareReleaseDestination(site,destination,verified);
    return {snapshot:digest,capture:held.root,build:verified.build,channel,roster:verified.roster,listingSha256:verified.listingSha256,files:Object.keys(verified.files).length,warnings:findings.length,destination:destination?resolve(destination):null};
  },async held=>{
    console.error("Checking the captured source for extra files.");
    const checked=await checkout.verifyCheckoutSnapshotV1(held.root,{signal,strictLinks:true,immutableFiles:true});
    assert(checked.ok&&checked.digest===digest&&checked.extra.length===0,"Capture has changed or extra files");
  });
  console.log(JSON.stringify(result));
}
if(process.argv[1]&&import.meta.url===pathToFileURL(resolve(process.argv[1])).href) await main();
