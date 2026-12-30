/** 🧪 Exercise actual change-set implementation only in fresh ticket scratch. */
import {strict as assert} from "node:assert";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const source=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts");
const {commitSetV1}=await import(source);
const scratch=mkdtempSync(join(import.meta.dir,"🗑️generated","ts-custody-"));
const bytes=(s:string)=>new TextEncoder().encode(s);
const stagedRoot=join(scratch,"stage");mkdirSync(stagedRoot);
const staged=join(stagedRoot,".a.set-x");
writeFileSync(join(stagedRoot,"a"),"original target");writeFileSync(staged,"unexplained staged custody");
let stops=0;
assert.equal(commitSetV1(stagedRoot,"x",[{path:"a",bytes:bytes("incoming")},{path:"b",bytes:bytes("incoming b")}],()=>++stops>1),false);
assert.equal(readFileSync(join(stagedRoot,"a"),"utf8"),"original target");
assert.equal(existsSync(staged),false);
const undoRoot=join(scratch,"undo");mkdirSync(join(undoRoot,".cache","f","sets","x","undo"),{recursive:true});
const undo=join(undoRoot,".cache","f","sets","x","undo","0");
writeFileSync(join(undoRoot,"a"),"original target");writeFileSync(undo,"unexplained undo custody");
const committed=commitSetV1(undoRoot,"x",[{path:"a",bytes:bytes("incoming")}]);
assert.equal(committed,true);assert.equal(readFileSync(join(undoRoot,"a"),"utf8"),"incoming");assert.equal(existsSync(undo),false);
console.log(JSON.stringify({scratch,stagedCollision:"overwritten-and-deleted",undoCollision:"overwritten-and-deleted",actualCommitSetV1:true}));
