import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {listIndexedFilesV1,type ListingPortsV1} from "../🟦️.ts";

const make=()=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"listing-")));return{root,put:(path:string,text="x")=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);}};};
const rules={skipDirectories:["skip"],accepts:(path:string)=>path.endsWith(".ts")||path.endsWith(".mjs")};
const counting=()=>{const reads:string[]=[];const ports:ListingPortsV1={readdir:(directory,options)=>{reads.push(directory);return (require("node:fs") as typeof import("node:fs")).readdirSync(directory,options);}};return{reads,ports};};
const plain=(root:string):string[]=>{const out:string[]=[];const fs=require("node:fs") as typeof import("node:fs");const walk=(dir:string)=>{for(const entry of fs.readdirSync(dir,{withFileTypes:true})){if(rules.skipDirectories.includes(entry.name))continue;const path=join(dir,entry.name);if(entry.isDirectory())walk(path);else if(entry.isFile()&&rules.accepts(path))out.push(path);}};walk(root);return out.sort();};

test("the listing equals a plain walk, and an unchanged tree reads no directory again",()=>{
 const {root,put}=make(),index=join(root,"..","listing-"+process.pid+".json"),{reads,ports}=counting();
 put("a/one.ts");put("a/b/two.mjs");put("a/b/ignored.txt");put("skip/three.ts");put("four.ts");
 const first=listIndexedFilesV1([root],rules,index,ports);
 expect([...first].sort()).toEqual(plain(root));
 const coldReads=reads.length;expect(coldReads).toBeGreaterThan(0);
 const second=listIndexedFilesV1([root],rules,index,ports);
 expect([...second].sort()).toEqual(plain(root));
 expect(reads.length).toBe(coldReads);
 rmSync(index,{force:true});rmSync(root,{recursive:true,force:true});
});

test("a changed directory is read again, an unchanged sibling is not, and removals and renames show",()=>{
 const {root,put}=make(),index=join(root,"..","listing-"+process.pid+"-b.json"),{reads,ports}=counting();
 put("a/one.ts");put("c/two.ts");
 listIndexedFilesV1([root],rules,index,ports);reads.length=0;
 const later=new Date(Date.now()+5000);
 put("a/new.ts");utimesSync(join(root,"a"),later,later);
 const after=listIndexedFilesV1([root],rules,index,ports);
 expect(reads).toEqual([join(root,"a")]);
 expect([...after].sort()).toEqual(plain(root));
 reads.length=0;
 const latest=new Date(Date.now()+10000);
 renameSync(join(root,"c"),join(root,"d"));utimesSync(root,latest,latest);
 const renamed=listIndexedFilesV1([root],rules,index,ports);
 expect([...renamed].sort()).toEqual(plain(root));
 expect(reads.sort()).toEqual([root,join(root,"d")].sort());
 rmSync(index,{force:true});rmSync(root,{recursive:true,force:true});
});

test("a corrupt, foreign or differently ruled index is replaced, never trusted",()=>{
 const {root,put}=make(),index=join(root,"..","listing-"+process.pid+"-c.json");
 put("a/one.ts");put("a/two.mjs");
 writeFileSync(index,"not json");
 expect([...listIndexedFilesV1([root],rules,index)].sort()).toEqual(plain(root));
 const onlyTs={skipDirectories:[],accepts:(path:string)=>path.endsWith(".ts")};
 expect(listIndexedFilesV1([root],onlyTs,index).map(path=>path.slice(root.length))).toEqual(["/a/one.ts"]);
 expect([...listIndexedFilesV1([root],rules,index)].sort()).toEqual(plain(root));
 rmSync(index,{force:true});rmSync(root,{recursive:true,force:true});
});

test("the listing can be cancelled and reports progress while it walks",()=>{
 const {root,put}=make();put("a/one.ts");put("b/two.ts");
 const stop=new AbortController(),seen:number[]=[];
 expect(()=>listIndexedFilesV1([root],rules,undefined,undefined,{signal:(stop.abort(),stop.signal)})).toThrow();
 listIndexedFilesV1([root],rules,undefined,undefined,{progress:count=>seen.push(count)});
 expect(seen.at(-1)).toBeGreaterThanOrEqual(3);
 rmSync(root,{recursive:true,force:true});
});
