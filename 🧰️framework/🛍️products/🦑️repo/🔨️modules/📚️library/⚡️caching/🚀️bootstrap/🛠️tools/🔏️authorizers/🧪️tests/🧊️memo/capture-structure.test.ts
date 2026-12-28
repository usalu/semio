import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{join,resolve}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedHeldV1,nxAuthorizerCapturedStructureV1}from"../../🟦️.ts";
import{sealedTreeDriftV1,sealedTreeOfCaptureV1}from"../../../../../../🏗️build/🏛️sealed/🟦️.ts";

test("a held capture keeps its own current directory observation, never an older memo",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"sc-")),memo=join(root,"memo.json"),signal=AbortSignal.timeout(30000),entry="entry.ts",original='export const value=1;';
 try{
  writeFileSync(join(root,entry),original);
  const cold=await captureNxAuthorizerSourcesV1(root,entry,signal,{memo:{file:memo}}),absence={kind:"absent" as const,path:"🧬️schema"};
  const before=JSON.parse(readFileSync(memo,"utf8"));expect(before.observations).toContainEqual(absence);
  expect(nxAuthorizerCapturedStructureV1(cold)?.observations).toContainEqual(absence);
  const warm=await captureNxAuthorizerSourcesV1(root,entry,signal,{memo:{file:memo}});expect(nxAuthorizerCapturedStructureV1(warm)).toEqual(nxAuthorizerCapturedStructureV1(cold));
  writeFileSync(join(root,entry),'export const value=2;');
  const reports:string[]=[];
  const repaired=await captureNxAuthorizerSourcesV1(root,entry,signal,{memo:{file:memo},report:text=>reports.push(text)});
  expect(reports.join("\n")).toContain("memo held except 1 changed file(s)");
  expect(repaired.manifest.sources).not.toEqual(warm.manifest.sources);
  expect(nxAuthorizerCapturedStructureV1(repaired)).toEqual(nxAuthorizerCapturedStructureV1(cold));
  mkdirSync(join(root,"🧬️schema"));writeFileSync(join(root,"🧬️schema","policy.json"),'{}');writeFileSync(join(root,entry),'export const = ;');
  const capture=await captureNxAuthorizerSourcesV1(root,entry,signal,{memo:{file:memo},proven:path=>path===entry?Buffer.from(original):undefined});
  expect(nxAuthorizerCapturedHeldV1(capture).has(entry)).toBe(true);const structure=nxAuthorizerCapturedStructureV1(capture);expect(structure).toBeDefined();
  const row=structure!.observations.find(x=>"path" in x&&x.path==="🧬️schema");using db=new Database(":memory:");const oracle=db.query("select json_extract(?,'$.kind') kind").get(JSON.stringify(row))as{kind:string};expect(oracle.kind).toBe("directory");expect(row).toEqual({kind:"directory",path:"🧬️schema",entries:[["policy.json","f"]]});
  const tree=sealedTreeOfCaptureV1(root,capture.manifest.sources,structure)!;expect(tree).toBeDefined();expect(sealedTreeDriftV1(root,tree).fresh).toBe(true);writeFileSync(join(root,"🧬️schema","late.json"),'{}');expect(sealedTreeDriftV1(root,tree).changed).toContain("🧬️schema");
  expect(JSON.parse(readFileSync(memo,"utf8")).observations).toContainEqual({kind:"absent",path:"🧬️schema"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an unproven missing required source remains refused",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"sc-"));try{writeFileSync(join(root,"entry.ts"),'import "./missing.ts";');await expect(captureNxAuthorizerSourcesV1(root,"entry.ts",AbortSignal.timeout(30000),{memo:{file:join(root,"memo.json")},proven:()=>undefined})).rejects.toThrow();}finally{rmSync(root,{recursive:true,force:true});}
});

/** 🧭️ Directory capture uses portable source coordinates and refuses unowned ancestors. */
test("memo directory capture follows the closed ancestor fixture",async()=>{
 const fixture=await Bun.file(new URL("./directory-capture.json",import.meta.url)).json(),{nxAuthorizerMemoDirectoriesV1}=await import("../../🧊️memo/🟦️.ts"),fs=await import("node:fs"),root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"dirs-"));
 try{mkdirSync(join(root,"a","b"),{recursive:true});writeFileSync(join(root,"file"),"x");const rows=await nxAuthorizerMemoDirectoriesV1(root,fixture.paths);expect(rows).toBeDefined();using db=new Database(":memory:");const sorted=db.query("select json_group_array(value) as value from (select value from json_each(?) order by cast(value as blob))").get(JSON.stringify(fixture.directories)) as {value:string};expect(rows!.map(row=>row.path)).toEqual(JSON.parse(sorted.value));for(const row of rows!){const stat=fs.lstatSync(join(root,row.path||"."),{bigint:true});expect([row.dev,row.ino]).toEqual([String(stat.dev),String(stat.ino)]);}for(const path of fixture.rejected)expect(await nxAuthorizerMemoDirectoriesV1(root,[path])).toBeUndefined();if(process.platform!=="win32"){fs.symlinkSync(join(root,"a"),join(root,"link"));expect(await nxAuthorizerMemoDirectoriesV1(root,["link/b/leaf.ts"])).toBeUndefined();}}finally{rmSync(root,{recursive:true,force:true});}
});

test("installed captures retain structure on cold, warm and partial memo paths",async()=>{const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"sc-installed-")),memo=join(root,"memo.json"),signal=AbortSignal.timeout(30000),entry="entry.ts",served:string[]=[];try{writeFileSync(join(root,entry),"export const value=1;");const run=()=>captureNxAuthorizerSourcesV1(root,entry,signal,{installed:true,memo:{file:memo,served:value=>served.push(value)}});const cold=await run(),warm=await run();writeFileSync(join(root,entry),"export const value=2;");const partial=await run();for(const capture of [cold,warm,partial]){const structure=nxAuthorizerCapturedStructureV1(capture);expect(structure).toBeDefined();expect(sealedTreeOfCaptureV1(root,capture.manifest.sources,structure)).toBeDefined();using db=new Database(":memory:");const oracle=db.query("select json_array_length(?) n").get(JSON.stringify(structure!.directories)) as {n:number};expect(oracle.n).toBeGreaterThan(0);}expect(served).toEqual(["capture","memo","memo"]);}finally{rmSync(root,{recursive:true,force:true});}});
