import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import { join,resolve } from "node:path";
import { bimArtifactReceiptPathsV1,runBimCandidateArtifactsV1 } from "./bim-candidate-artifacts.ts";
import vectors from "./bim-candidate-artifacts.vectors.json";

const root=resolve(import.meta.dirname,"🗑️generated"),sourcePath=join(root,"bim-candidate-source-release.json");
const sourceCut="a".repeat(64),component="b".repeat(64),sealed="c".repeat(64);
const stored=(value:unknown)=>Buffer.from(JSON.stringify(value));
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");
const source=stored({schema:"semio.bim.candidate-source/v1",digest:sourceCut}),sourcePin=sha(source);
const baselinePin="1".repeat(64);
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
  const report=stored({candidateReceipt:sourcePin,buildReceipt:sha(build),baselinePin:"foreign" in row&&row.foreign==="baseline"?"3".repeat(64):baselinePin,sourceCut,componentSha256:"foreign" in row&&row.foreign==="package"?"e".repeat(64):component,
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
      expect(args).toEqual(phase==="build"?[sourcePath,sourcePin]:[sourcePath,sourcePin,paths.build,sha(build),site,baselinePin,"--previous","old.json","oldpin"]);
      bytes.set(paths[phase],phase==="build"?build:report);
    },
  });
  if(row.valid)expect((await job).package).toEqual({path:paths.package,pin:sha(report)});
  else await expect(job).rejects.toThrow();
  expect(calls).toEqual(row.expected);
});
