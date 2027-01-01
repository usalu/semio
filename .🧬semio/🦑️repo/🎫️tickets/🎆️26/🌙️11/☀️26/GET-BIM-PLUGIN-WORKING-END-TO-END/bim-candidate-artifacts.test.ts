import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { join,posix,resolve } from "node:path";
import { bimArtifactReceiptPathsV1,bimPageStartProducerPinV1,assertBimPageStartHtmlV1,runBimCandidateArtifactsV1 } from "./bim-candidate-artifacts.ts";
import vectors from "./bim-candidate-artifacts.vectors.json";

const root=resolve(import.meta.dirname,"🗑️generated"),sourcePath=join(root,"bim-candidate-source-release.json");
const sourceCut="a".repeat(64),component="b".repeat(64),sealed="c".repeat(64);
const stored=(value:unknown)=>Buffer.from(JSON.stringify(value));
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");
const source=stored({schema:"semio.bim.candidate-source/v1",digest:sourceCut}),sourcePin=sha(source);
const baselinePin="1".repeat(64),producerPin=bimPageStartProducerPinV1();
const paths=bimArtifactReceiptPathsV1(root,sourcePin,baselinePin),site=join(root,"site.exact");
test("build and package share the generated file URL and resolved receipt paths",()=>{
  expect(bimArtifactReceiptPathsV1(fileURLToPath(new URL("./🗑️generated/",import.meta.url)),sourcePin,baselinePin)).toEqual(paths);
});
test("a Pages baseline rebind preserves the build and gets a fresh package receipt",()=>{
  const rebound=bimArtifactReceiptPathsV1(root,sourcePin,"2".repeat(64));
  expect(rebound.build).toBe(paths.build);
  expect(rebound.package).not.toBe(paths.package);
});
for(const row of vectors)test("release artifact handoff "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`select case when ?3 is not null or (?2 and not ?1) then '[]' else
    (select json_group_array(phase) from (select 'build' phase where not ?1 union all select 'package' where not ?2)) end as steps`)
    .get(Number(row.build),Number(row.pack),"foreign" in row?row.foreign:null) as {steps:string};
  expect(JSON.parse(oracle.steps)).toEqual(row.expected);
  const bytes=new Map([[sourcePath,source]]);
  const build=stored({candidateReceipt:sourcePin,candidateDigest:"foreign" in row&&row.foreign==="build"?"f".repeat(64):sourceCut,compiler:{componentSha256:component}});
  const report=stored({pageStartSha256:producerPin,candidateReceipt:sourcePin,buildReceipt:sha(build),baselinePin:"foreign" in row&&row.foreign==="baseline"?"3".repeat(64):baselinePin,sourceCut,componentSha256:"foreign" in row&&row.foreign==="package"?"e".repeat(64):component,
    candidateSha256:sealed,compact:site,rawReceiptPath:join(root,"raw.json"),rawReceiptSha256:"d".repeat(64)});
  if(row.build)bytes.set(paths.build,build);
  if(row.pack)bytes.set(paths.package,report);
  const calls:string[]=[];
  const job=runBimCandidateArtifactsV1({root,sourcePath,sourcePin,baselinePin,previous:["--previous","old.json","oldpin"],signal:new AbortController().signal},{
    async read(path){return bytes.get(path)},
    async verifyBuild(read){expect(read).toEqual({path:paths.build,pin:sha(build)});return JSON.parse(build.toString());},
    async verifyPackage(receipt){expect(receipt.compact).toBe(site);},
    output:()=>site,
    async execute(phase,args){
      calls.push(phase);
      expect(args).toEqual(phase==="build"?[sourcePath,sourcePin]:[sourcePath,sourcePin,paths.build,sha(build),site,baselinePin,producerPin,"--previous","old.json","oldpin"]);
      bytes.set(paths[phase],phase==="build"?build:report);
    },
  });
  if(row.valid)expect((await job).package).toEqual({path:paths.package,pin:sha(report)});
  else await expect(job).rejects.toThrow();
  expect(calls).toEqual(row.expected);
});

test("artifact source selection forwards explicit intent",async()=>{
 const {selectBimCandidateArtifactSourceV1}=await import("./bim-candidate-artifacts.ts");
 const {bimCombinedScheduleIntentV1}=await import("./bim-final-source.ts");
 const calls:unknown[]=[];
 const select=async(...args:unknown[])=>{calls.push(args[4]);return {path:sourcePath,bytes:source,profile:"schedule-outline" as const}};
 await selectBimCandidateArtifactSourceV1(root,sourcePin,new AbortController().signal,async()=>source,undefined,select);
 await selectBimCandidateArtifactSourceV1(root,sourcePin,new AbortController().signal,async()=>source,{sourceIntent:bimCombinedScheduleIntentV1},select);
 expect(calls).toEqual([undefined,{intent:bimCombinedScheduleIntentV1}]);
});

test("changing the startup producer changes only the package receipt key",()=>{
 const a=bimArtifactReceiptPathsV1(root,sourcePin,baselinePin,"a".repeat(64)),b=bimArtifactReceiptPathsV1(root,sourcePin,baselinePin,"b".repeat(64));
 expect(a.build).toBe(b.build);expect(a.package).not.toBe(b.package);
});

test("emitted startup must match the pinned producer",async()=>{
 const {pageScript}=await import("./site/page-start.js"),html=Buffer.from(pageScript("/entry.js",[],[]));
 await expect(assertBimPageStartHtmlV1(html,producerPin)).resolves.toBeUndefined();
 await expect(assertBimPageStartHtmlV1(Buffer.from("<html>old</html>"),producerPin)).rejects.toThrow();
 await expect(assertBimPageStartHtmlV1(html,"f".repeat(64))).rejects.toThrow();
});

test("reused package with a different startup producer is rejected",async()=>{
 const build=stored({candidateReceipt:sourcePin,candidateDigest:sourceCut,compiler:{componentSha256:component}}),report=stored({pageStartSha256:"f".repeat(64),candidateReceipt:sourcePin,buildReceipt:sha(build),baselinePin,sourceCut,componentSha256:component,candidateSha256:sealed,compact:site,rawReceiptPath:join(root,"raw.json"),rawReceiptSha256:"d".repeat(64)}),files=new Map([[sourcePath,source],[paths.build,build],[paths.package,report]]);
 await expect(runBimCandidateArtifactsV1({root,sourcePath,sourcePin,baselinePin,previous:[],signal:new AbortController().signal},{read:async path=>files.get(path),execute:async()=>{throw Error("unexpected execution")},verifyBuild:async()=>JSON.parse(build.toString()),verifyPackage:async()=>{},output:()=>site})).rejects.toThrow("Packaged candidate differs");
});

test("the package identity binds every local file in the finisher and service-worker closure", async () => {
  const site = fileURLToPath(new URL("./site/", import.meta.url));
  const source = new Map<string, Uint8Array>();
  const pending = ["finish-1228.mjs", "storage-worker.ts"];
  for (const name of pending) {
    if (source.has(name)) continue;
    const bytes = await Bun.file(join(site, name)).bytes();
    source.set(name, bytes);
    const text = new TextDecoder().decode(bytes);
    for (const match of text.matchAll(/(?:from\s+|import\s*\()(["'])(\.\/[^"']+)\1/g)) {
      pending.push(posix.normalize(posix.join(posix.dirname(name), match[2]!)));
    }
  }
  expect(source.has("range.mjs")).toBe(true);
  expect(source.has("page-start.js")).toBe(true);
  const digest = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
  const entries = [...source.keys()].sort().map(name => [name, digest(source.get(name)!)]);
  expect(bimPageStartProducerPinV1()).toBe(digest(JSON.stringify(entries)));
});
