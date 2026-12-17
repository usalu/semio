import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { applyPatch, createPatch } from "diff";

const names=["compose-biscuit-contract","stage-biscuit-catalogue","stage-biscuit-flow","stage-biscuit-replay","stage-biscuit-replay-law","stage-biscuit-editor","stage-biscuit-editor-command","stage-biscuit-editor-law"];
const originals=new Map(),output=new Map();
for(const name of names){
    const module=await import("./"+name+".mjs");
    for(const [path,before,after] of module.plannedEdits){
        if(!originals.has(path))originals.set(path,before);
        const current=output.has(path)?output.get(path):before;
        let next;
        if(before===null){
            assert.equal(current,null,path);
            next=after;
        }else if(Buffer.isBuffer(before)){
            assert(Buffer.isBuffer(current)&&current.equals(before),path);
            next=after;
        }else if(current===before){
            next=after;
        }else{
            next=applyPatch(current,createPatch(path,before,after));
            assert.notEqual(next,false,name+" "+path);
        }
        output.set(path,next);
    }
}
const fmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for(const [path,before] of originals){
    const current=await readFile(path).catch(error=>error.code==="ENOENT"?null:Promise.reject(error));
    assert(before===null?current===null:current?.equals(Buffer.from(before)),path);
    if(!path.endsWith(".rs")) continue;
    const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(output.get(path)),stdout:"ignore",stderr:"pipe"});
    assert.equal(r.exitCode,0,path+" "+r.stderr.toString());
}
export const plannedEdits=Array.from(output,([path,after])=>[path,originals.get(path),after]);
console.log("Composed "+plannedEdits.length+" Biscuit Joiner paths up to editor and replay layers. Archive remains a separate staged overlay.");
