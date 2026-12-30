import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import cases from "./full-editor-touch-report-cases.json" with {type:"json"};
import {readFullEditorTouchReportV1} from "./full-editor-touch-report.ts";

const site="/verified/site",siteId="0123456789abcdef",manifestSha256="a".repeat(64);
const fixtureBytes=await readFile(join(import.meta.dirname,"full-editor-touch.json"));
const fixture=JSON.parse(fixtureBytes.toString("utf8"));
const fixtureSha256=createHash("sha256").update(fixtureBytes).digest("hex");
const expected={site,siteId,manifestSha256};
const complete={
 schema:"semio.jack.full-editor-touch/v1",...expected,fixtureSha256,
 browser:"chromium",viewport:fixture.viewport,emulatedTouch:true,renderer:"cpu-fallback",
 editorName:fixture.editorName,query:fixture.query,resultColumn:fixture.resultColumn,
 queryCompleted:true,resultCell:"b",initialSelection:{selectedIds:[]},selected:{selectedIds:["a"]},
};

test("the full-editor mobile witness is tied to completion and to the exact candidate",async()=>{
 const folder=await mkdtemp(join(import.meta.dirname,"🗑️generated","editor-touch-law-")),file=join(folder,"full-editor-touch.json");
 try{
  await expect(readFullEditorTouchReportV1(file,expected)).rejects.toMatchObject({code:"ENOENT"});
  using oracle=new Database(":memory:");
  const valid=oracle.query(`
   select (json_extract(?1,'$.site')=?2 and json_extract(?1,'$.siteId')=?3
    and json_extract(?1,'$.manifestSha256')=?4 and json_extract(?1,'$.fixtureSha256')=?5
    and json_extract(?1,'$.viewport.width')=?6 and json_extract(?1,'$.viewport.height')=?7
    and json_extract(?1,'$.emulatedTouch')=1 and json_extract(?1,'$.queryCompleted')=1
    and length(trim(json_extract(?1,'$.resultCell')))>0 and json_extract(?1,'$.renderer')='cpu-fallback'
    and json_array_length(?1,'$.selected.selectedIds')>0
    and json_extract(?1,'$.selected.selectedIds')<>json_extract(?1,'$.initialSelection.selectedIds')) as valid`);
  for(const entry of cases){
   const bytes=JSON.stringify({...complete,...entry.patch});
   const independent=valid.get(bytes,site,siteId,manifestSha256,fixtureSha256,fixture.viewport.width,fixture.viewport.height) as {valid:number};
   expect(Boolean(independent.valid),entry.name).toBe(entry.pass);
   await writeFile(file,bytes);
   if(entry.pass)expect((await readFullEditorTouchReportV1(file,expected)).toString()).toBe(bytes);
   else await expect(readFullEditorTouchReportV1(file,expected),entry.name).rejects.toThrow();
  }
 }finally{await rm(folder,{recursive:true,force:true});}
});
