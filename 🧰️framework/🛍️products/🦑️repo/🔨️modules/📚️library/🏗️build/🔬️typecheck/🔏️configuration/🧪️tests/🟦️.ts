import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {typecheckAttemptPathV1,typecheckSelectionPathsV1,typecheckSelectionV1,withTypecheckBuildInfoV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const root=(()=>{
 let directory=import.meta.dir;
 while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);
 return directory;
})();
const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;
const compiler=join(root,"node_modules/typescript/lib/tsc.js");

test("selected configuration fingerprints match the neutral vectors",()=>{
 for(const row of fixture.selections){
  expect(typecheckSelectionV1(fixture.project,[row.file],fixture.typeRoots,row.aliases as Readonly<Record<string,readonly string[]>>)).toBe(row.fingerprint);
 }
});

test.skipIf(!scratch)("concurrent compiler selections stay distinct and their last settled build info stays warm",async()=>{
 const area=mkdtempSync(join(scratch!,"tc-selection-"));
 const aliases1={alpha:["first"],zulu:["last"]},aliases2={zulu:["last"],alpha:["first"]};
 try{
  const path=(file:string)=>join(area,file);
  writeFileSync(path(fixture.project.tsconfig),JSON.stringify({compilerOptions:{strict:true,noEmit:true,types:[]}}));
  for(const [name,body] of Object.entries(fixture.files))writeFileSync(path(name),body);
  const selection=(file:string)=>typecheckSelectionV1(fixture.project,[file],fixture.typeRoots);
  expect(typecheckSelectionV1(fixture.project,["a.ts"],fixture.typeRoots,aliases1)).toBe(typecheckSelectionV1(fixture.project,["a.ts"],fixture.typeRoots,aliases2));
  expect(typecheckSelectionV1(fixture.project,["a.ts"],fixture.typeRoots,aliases1)).not.toBe(selection("a.ts"));
  const configs=["a.ts","b.ts"].map(name=>{
   const layout=typecheckSelectionPathsV1(area,fixture.project.id,selection(name));
   writeFileSync(layout.configuration,JSON.stringify({extends:path(fixture.project.tsconfig),
    compilerOptions:{noEmit:true,incremental:true,tsBuildInfoFile:layout.incremental},files:[path(name)]}));
   return layout;
  });
  const compile=(layout:typeof configs[number])=>withTypecheckBuildInfoV1(layout.configuration,layout.incremental,false,undefined,async attempt=>{
   const child=Bun.spawn([process.execPath,compiler,"-p",layout.configuration,"--tsBuildInfoFile",typecheckAttemptPathV1(area,attempt!),"--extendedDiagnostics"],
     {stdout:"pipe",stderr:"pipe"});
   const [status,output,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
   return {status,output,stderr};
  });
  const [clean,bad]=await Promise.all(configs.map(compile));
  expect(clean!.status,clean!.output+clean!.stderr).toBe(0);
  expect(bad!.status,bad!.output+bad!.stderr).toBe(2);
  expect(bad!.output).toContain(fixture.expectedDiagnostic);
  expect(configs.every(row=>existsSync(row.incremental))).toBe(true);
  expect(configs[0]!.incremental).not.toBe(configs[1]!.incremental);
  expect(clean!.output).toMatch(/^Check time:/mu);
  const warm=await compile(configs[0]!);
  expect(warm.status,warm.output+warm.stderr).toBe(0);
  expect(warm.output).not.toMatch(/^Check time:\s+(?!0\.00s)/mu);
  const previous=readFileSync(configs[0]!.incremental,"utf8"),cancel=new AbortController();
  await withTypecheckBuildInfoV1(configs[0]!.configuration,configs[0]!.incremental,false,cancel.signal,async attempt=>{
   writeFileSync(typecheckAttemptPathV1(area,attempt!),"cancelled write");
   cancel.abort();
   return {status:null};
  });
  expect(readFileSync(configs[0]!.incremental,"utf8")).toBe(previous);
  let release!:()=>void;
  const settled=new Promise<void>(resolve=>{release=resolve;});
  let firstAttempt="";
  const late=withTypecheckBuildInfoV1(configs[0]!.configuration,configs[0]!.incremental,false,undefined,async attempt=>{
   firstAttempt=attempt!;
   await settled;
   writeFileSync(typecheckAttemptPathV1(area,attempt!),"late state");
   return {status:0};
  });
  await withTypecheckBuildInfoV1(configs[0]!.configuration,configs[0]!.incremental,false,undefined,async attempt=>{
   expect(attempt).not.toBe(firstAttempt);
   writeFileSync(typecheckAttemptPathV1(area,attempt!),"earlier settlement");
   return {status:0};
  });
  release();
  await late;
  expect(readFileSync(configs[0]!.incremental,"utf8")).toBe("earlier settlement");
  expect(readdirSync(area).filter(name=>name.startsWith(".tc-"))).toEqual([]);
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);
