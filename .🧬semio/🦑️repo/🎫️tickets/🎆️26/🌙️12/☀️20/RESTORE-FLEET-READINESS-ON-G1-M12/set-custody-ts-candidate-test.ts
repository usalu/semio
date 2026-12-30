/** 🧪 Test the fail-closed staging candidate against the pinned source in memory. */
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const source=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts");
const original=readFileSync(source,"utf8");
assert.equal(createHash("sha256").update(original).digest("hex"),"7c52e309ab0308b217206b46060719c7d59f4a4c672f3c8ebce04906cc133af9");
const start=original.indexOf("export function commitSetV1("),end=original.indexOf("\n/** 🔁️ The sets whose commit began",start);
assert(start>=0&&end>start);
const candidate=readFileSync(join(import.meta.dir,"set-custody-ts-candidate.txt"),"utf8").trimEnd();
const joined=(original.slice(0,start)+candidate+original.slice(end)).replace('"../../🎣️tiers/🟦️.ts"',JSON.stringify(pathToFileURL(resolve(dirname(source),"../../🎣️tiers/🟦️.ts")).href));
const js=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(joined);
const {commitSetV1}=await import(`data:text/javascript;base64,${Buffer.from(js).toString("base64")}`);
const scratch=mkdtempSync(join(import.meta.dir,"🗑️generated","ts-candidate-"));
const data=(s:string)=>new TextEncoder().encode(s);
const setup=(name:string)=>{const dir=join(scratch,name);mkdirSync(dir);return dir;};
const files=[{path:"a",bytes:data("incoming")},{path:"b",bytes:data("incoming b")}];
const stage=setup("stage");writeFileSync(join(stage,"a"),"old a");writeFileSync(join(stage,".a.set-x"),"unexplained staged");
assert.throws(()=>commitSetV1(stage,"x",files));assert.equal(readFileSync(join(stage,".a.set-x"),"utf8"),"unexplained staged");assert.throws(()=>commitSetV1(stage,"x",files));
const undo=setup("undo");mkdirSync(join(undo,".cache/f/sets/x/undo"),{recursive:true});writeFileSync(join(undo,".cache/f/sets/x/undo/0"),"unexplained undo");writeFileSync(join(undo,"a"),"old a");
assert.throws(()=>commitSetV1(undo,"x",files));assert.equal(readFileSync(join(undo,".cache/f/sets/x/undo/0"),"utf8"),"unexplained undo");assert.equal(readFileSync(join(undo,"a"),"utf8"),"old a");
const late=setup("late");writeFileSync(join(late,"a"),"old a");
assert.equal(commitSetV1(late,"x",files,()=>false,(done:number)=>{if(done===1)writeFileSync(join(late,"b"),"late local target");}),false);
assert.equal(readFileSync(join(late,"b"),"utf8"),"late local target");assert.equal(readFileSync(join(late,"a"),"utf8"),"old a");assert.equal(readFileSync(join(late,".a.set-x"),"utf8"),"incoming");assert(existsSync(join(late,".cache/f/sets/x/intent.json")));assert.throws(()=>commitSetV1(late,"x",files));
console.log(JSON.stringify({scratch,stage:"retained",undo:"retained",lateTarget:"retained",repeat:"refused",targetMutation:false}));
