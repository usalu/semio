/** 🧪️ The tool check: the shared vectors (today's three faults among them) played with the builder's own functions, and by the Python oracle. Vectors are read from memory; nothing is written.
 * @see ../🧬️schema/🔣️.json */
import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname} from "node:path";
import {TOOL_CHECK_POLICY_V1,toolAlreadyOnLiveV1,toolCheckV1,toolFoldV1,toolTextV1,toolVerdictV1} from "../🟦️.ts";
import {toolBuilderPortsV1,toolLastGoodV1,toolViewV1} from "../🔌️builder/🟦️.ts";
import {runToolCheckV1,ToolNotRunV1} from "../🏃️run/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import vectors from "./🧫️fixtures/🔣️.json";

const ROOT=resolve(import.meta.dir,"../../../../../../../..");
const valid=(definition:string,value:unknown):boolean=>new Ajv({strict:false}).compile({$ref:`#/definitions/${definition}`,definitions:schema.definitions})(value) as boolean;
type Files=Record<string,string>;
const run=async(row:(typeof vectors.cases)[number],files:Files=row.files as unknown as Files)=>{
 const view={read:(path:string)=>files[path]===undefined?undefined:new TextEncoder().encode(files[path])},same=new Set((row as {same?:string[]}).same??[]);
 const last=toolLastGoodV1([Object.entries(row.last as unknown as Record<string,Files>).map(([path,imports])=>({path,sha256:same.has(path)?createHash("sha256").update(files[path]!).digest("hex"):"",imports}))]);
 return toolCheckV1(row.members,view,last,await toolBuilderPortsV1(ROOT,view,last,"en"));
};

describe("tool check",()=>{
 test("schema-valid vectors and a policy that never expires",()=>{
  expect([valid("Vectors",vectors),valid("Policy",TOOL_CHECK_POLICY_V1),TOOL_CHECK_POLICY_V1.uncheckedAfterMs]).toEqual([true,true,null]);
 });
 test.each(vectors.cases)("$id",async row=>{
  const found=(await run(row)).findings,live=(row as {live?:Files}).live;
  const marked=live===undefined?found:toolAlreadyOnLiveV1(found,(await run(row,live)).findings);
  const key=(item:{path:string;line:number;kind:string;target:string|null})=>`${item.path}\0${item.line}\0${item.kind}\0${item.target}`;
  expect(marked.map(({reason:_,distance:_d,chain:_c,branch:_b,...rest})=>rest).sort((a,b)=>key(a).localeCompare(key(b)))).toEqual([...row.findings].sort((a,b)=>key(a).localeCompare(key(b))) as never);
 },60000);
 test.each(vectors.cases.filter(row=>"shown" in row))("the first lines of $id name the place to change",async row=>{
  const shown=toolFoldV1((await run(row)).findings).map(({head,behind})=>({path:head.path,line:head.line,kind:head.kind,behind,chain:head.chain}));
  expect(shown).toEqual((row as unknown as {shown:typeof shown}).shown);
 },60000);
 test("later stages lie over earlier ones, with their deletions",()=>{
  const root=mkdtempSync(join(tmpdir(),"tool-view-")),write=(path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
  try{
   for(const [path,text] of Object.entries({"a":"live","b":"live","c":"live","one/stage.json":'{"deletes":["b"]}',"one/tree/a":"one","one/tree/c":"one","two/stage.json":'{"deletes":["c"]}',"two/tree/a":"two"}))write(path,text);
   const view=toolViewV1(root,[join(root,"one"),join(root,"two")]),read=(path:string)=>view.read(path)===undefined?null:Buffer.from(view.read(path)!).toString();
   expect([read("a"),read("b"),read("c")]).toEqual(["two",null,null]);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
 test("a run without a last good list has not passed",async()=>{
  const root=mkdtempSync(join(tmpdir(),"tool-run-"));
  try{await expect(runToolCheckV1({root,language:"en",members:["a"]})).rejects.toBeInstanceOf(ToolNotRunV1);}finally{rmSync(root,{recursive:true,force:true});}
 });
 test.each(vectors.verdicts)("verdict $findings $release",row=>{expect(toolVerdictV1(row.findings,row.release)).toEqual(row.verdict as never);});
 test("the Python oracle agrees",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.cases.length+vectors.verdicts.length,failures:[]}]);
 });
 test("every text speaks English and German",()=>{
  for(const key of Object.keys(texts))expect([toolTextV1(key as never,"en").length>0,toolTextV1(key as never,"de").length>0]).toEqual([true,true]);
 });
});
