/** 📚 Captures the exact installed R372 cut against the authenticated release journal. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {captureR372Predecessor,readR372Ordinary,type SourceReader} from "./ifc-r372-source-cut.ts";

type Entry={file:string;before:string;after:string;bytes:number};
const root=resolve(import.meta.dirname,"🗑️generated/r372-publication-journal");
const readyPin="6b9ad940d67c9e4bb65756517e67abe16b91842b8b4cbfb4ece3f8fb85fbb113";
const planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
function read(dir:string,name:string){
 const path=join(dir,name);
 assert.ok(path.length<=256&&lstatSync(path).isFile()&&realpathSync(path)===path);
 return readFileSync(path,"utf8");
}

export function captureInstalledR372(readOrdinary:SourceReader=readR372Ordinary,journal=root){
 assert.equal(realpathSync(journal),journal);
 const raw=read(journal,"ready.json");
 assert.equal(digest(raw),readyPin);
 const {files}=JSON.parse(raw) as {files:Entry[]};
 const receipt={version:1,scope:"ifc-standalone-pn-and-quarter-turn",files};
 assert.equal(digest(JSON.stringify(receipt,null,2)+"\n"),planPin);
 const before=new Map<string,string>(),updates=new Map<string,string>();
 for(const [index,row] of files.entries()){
  const target=resolve(row.file),old=read(journal,index+"-before"),next=read(journal,index+"-after");
  assert.equal(digest(old),row.before);
  assert.equal(digest(next),row.after);
  assert.equal(Buffer.byteLength(next),row.bytes);
  assert.equal(readOrdinary(target),next);
  before.set(target,old);
  updates.set(target,next);
 }
 const predecessor=captureR372Predecessor(path=>before.get(path)??readOrdinary(path));
 assert.ok(predecessor);
 const installed=new Map([...predecessor,...updates]);
 assert.ok([...installed].every(([path,text])=>readOrdinary(path)===text));
 return {predecessor,installed,receipt,updates};
}
