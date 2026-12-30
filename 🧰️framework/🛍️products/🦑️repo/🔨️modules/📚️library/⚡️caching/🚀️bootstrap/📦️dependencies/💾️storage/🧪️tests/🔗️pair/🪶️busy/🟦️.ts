import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import ts from "typescript";
import * as fs from "node:fs";
import {tmpdir} from "node:os";
import {join,posix,win32} from "node:path";
import {withArtifactRelativeDirectoryV1,type ArtifactRelativeDirectoryV1} from "../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};

const names=["javascriptDependencySourcePairPlanV1","javascriptDependencySourcePairPhysicalV1","withJavascriptDependencySourceDirectoryPairV1"];
const source=fs.readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("busy.ts",source,ts.ScriptTarget.Latest,true);
const text=names.map(name=>{const node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error(name);return node.getText(tree);}).join("\n");
const code=ts.transpileModule(text+";return withJavascriptDependencySourceDirectoryPairV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
type Open=typeof withArtifactRelativeDirectoryV1;
type Pair=(target:string,parent:string,check:()=>void,body:(target:ArtifactRelativeDirectoryV1,parent:<T>(check:()=>void,run:(directory:ArtifactRelativeDirectoryV1)=>Promise<T>)=>Promise<T>)=>Promise<void>)=>Promise<void>;
const pairWith=(open:Open):Pair=>new Function("posix","win32","join","process","lstatSync","withArtifactRelativeDirectoryV1",code)(posix,win32,join,process,fs.lstatSync,open);
const folders=():Readonly<{root:string;target:string;parent:string;busy:string}>=>{
 const root=fs.realpathSync(fs.mkdtempSync(join(tmpdir(),"busy-"))),busy=join(root,"cache"),target=join(busy,"store","t"),parent=join(root,"p");
 for(const path of [target,parent])fs.mkdirSync(path,{recursive:true});
 return{root,target,parent,busy};
};

for(const row of rows)test.skipIf(process.platform==="win32")("a folder on the way that others write to: "+row.name,async()=>{
 const {root,target,parent,busy}=folders(),db=new Database(":memory:");let tries=0,bodies=0,changes=0,error:unknown;
 const open:Open=(path,check,body)=>{tries++;return withArtifactRelativeDirectoryV1(path,check,body);};
 const check=():void=>{if(bodies===0&&tries<=row.busyTries)fs.mkdirSync(join(busy,"probe-"+(++changes)));};
 try{
  const expected=db.query("SELECT min(?1+1,8) AS tries,?1<8 AS accepted").get(row.busyTries) as {tries:number;accepted:number};
  try{await pairWith(open)(target,parent,check,async(_target,withParent)=>{bodies++;fs.mkdirSync(join(busy,"while-writing"));await withParent(()=>{},async directory=>{await directory.withNewFile("proof",async file=>{const bytes=Buffer.from("proof");file.write(bytes,0,bytes.length,0);file.sync();});});});}catch(failure){error=failure;}
  expect({tries,bodies,accepted:error===undefined},String(error)).toEqual({tries:expected.tries,bodies:expected.accepted,accepted:expected.accepted===1});
  expect(fs.existsSync(join(parent,"proof"))).toBe(expected.accepted===1);
 }finally{db.close();fs.rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("a failure after the body has begun is never repeated, and a cancellation ends at once",async()=>{
 const {root,target,parent,busy}=folders(),inside=Error("inside"),stopped=Error("stopped");let bodies=0,tries=0,calls=0;
 const open:Open=(path,check,body)=>{tries++;return withArtifactRelativeDirectoryV1(path,check,body);};
 try{
  await expect(pairWith(open)(target,parent,()=>{},async()=>{bodies++;throw inside;})).rejects.toBe(inside);
  expect([tries,bodies]).toEqual([1,1]);tries=0;
  await expect(pairWith(open)(target,parent,()=>{if(tries===1&&++calls>1){fs.mkdirSync(join(busy,"late-"+calls));throw stopped;}},async()=>{bodies++;})).rejects.toBe(stopped);
  expect([tries,bodies]).toEqual([1,1]);
 }finally{fs.rmSync(root,{recursive:true,force:true});}
});
