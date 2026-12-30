import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { pathToFileURL } from "node:url";

const checkout = process.argv[2];
assert(checkout && isAbsolute(checkout));
const source = (path: string) => pathToFileURL(join(checkout, path)).href;
const { withLocalSiteSourceProofV1 } = await import(source("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🟦️.ts"));
const { captureCheckoutSnapshotV1 } = await import(source("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { cargoProvenanceRowsDigestV1 } = await import(source("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));
const fixture = await mkdtemp(join(import.meta.dirname,"🗑️generated","p"));
const workspace = join(fixture,"work"), previous = process.env.SEMIO_LAND_CACHE;
process.env.SEMIO_LAND_CACHE = fixture;
try {
  const signal = new AbortController().signal;
  const sha = (text: string) => createHash("sha256").update(text).digest("hex");
  const sourceName = "owner.txt", hubLock = "🌎️hub/Cargo.lock", manifest = "component/Cargo.toml";
  const lock = (selected: string, unrelated: string) => [
    "version = 4",
    "",
    '[[package]]',
    'name = "trinity-fixture"',
    'version = "1.0.0"',
    'dependencies = ["reachable"]',
    "",
    '[[package]]',
    'name = "reachable"',
    'version = "' + selected + '"',
    "",
    '[[package]]',
    'name = "unrelated"',
    'version = "' + unrelated + '"',
    "",
  ].join("\n");
  const originalLock=lock("1.0.0","1.0.0");
  const input = {
    [sourceName]:"owned source\n",
    [hubLock]:originalLock,
    [manifest]:'[package]\nname = "trinity-fixture"\nversion = "1.0.0"\n',
  };
  for (const [file, text] of Object.entries(input)) {
    const target = join(workspace,file);
    await mkdir(join(target,".."),{recursive:true});
    await writeFile(target,text);
  }
  const rows = Object.entries(input).map(([file,text])=>[file,sha(text)] as const)
    .sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
  const sourceTreeDigest = cargoProvenanceRowsDigestV1(rows);
  const model = {
    intent:{ mode:"release", cratePath:"component" },
    receipt:{ profile:"release",sourceTreeDigest },
    sources:{ rows,sourceTreeDigest },
    recheck:async()=>{},
  };
  const capture = () => captureCheckoutSnapshotV1({
    workspace,state:join(fixture,"state"),entries:[sourceName,"🌎️hub","component"],signal,settle:false,
  });
  const retained = await capture();
  assert.notEqual(retained.digest,sourceTreeDigest);

  let leaked: (()=>Promise<void>) | undefined;
  assert.equal(await withLocalSiteSourceProofV1(workspace,[model],retained.digest,signal,async recheck=>{
    leaked=recheck;
    await recheck();
    return "exact";
  }),"exact");
  await assert.rejects(() => leaked!(), /released|closed|expired|active/iu);
  await assert.rejects(withLocalSiteSourceProofV1(workspace,[{...model,receipt:{...model.receipt,profile:"prototype"}}],retained.digest,signal,async()=>assert.fail("Nonrelease model admitted")));

  await writeFile(join(workspace,hubLock),lock("1.0.0","2.0.0"));
  const wrongSnapshot = await capture();
  await withLocalSiteSourceProofV1(workspace,[model],retained.digest,signal,async recheck=>recheck());
  await writeFile(join(workspace,hubLock),originalLock);
  await assert.rejects(withLocalSiteSourceProofV1(workspace,[model],wrongSnapshot.digest,signal,async()=>assert.fail("Unrelated source capture admitted")));

  await writeFile(join(workspace,hubLock),lock("2.0.0","1.0.0"));
  await assert.rejects(withLocalSiteSourceProofV1(workspace,[model],retained.digest,signal,async()=>assert.fail("Reachable lock drift admitted")));
  await writeFile(join(workspace,hubLock),originalLock);
  await assert.rejects(withLocalSiteSourceProofV1(workspace,[model],retained.digest,signal,async()=>{
    await writeFile(join(workspace,sourceName),"drifted\n");
  }));
  console.log("The held release proof verified exact checkout identity, accepted only equivalent lock drift, refused live source drift and expired its callback.");
} finally {
  if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;
  else process.env.SEMIO_LAND_CACHE=previous;
  await rm(fixture,{recursive:true,force:true});
}
