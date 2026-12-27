import {afterAll,expect,test} from "bun:test";
import {declarePackedReaderV1} from "../../../🗜️packed/🎓️reader/🧪️tests/🧰️declared.ts";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,truncateSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawn,spawnSync} from "node:child_process";
import vectors from "./🔣️.json" with {type:"json"};
import {casObjectPathV1} from "../../🟦️.ts";
import {casPackedPathV1,packCasBytesSyncV1,readCasPackedSyncV1} from "../../../🗜️packed/🟦️.ts";
import {hasCasObjectSyncV1,putCasFileSyncV1,putCasObjectSyncV1,readCasObjectSyncV1,restoreCasObjectSyncV1} from "../🟦️.ts";

declarePackedReaderV1(join(tmpdir(),"semio-declared-reader-"+process.pid));

/** 🗜️ Contract: a file put into a store on another volume is kept packed when that pays, a file on the same volume stays a clone, and every synchronous reader sees the same content whichever form an object has; a damaged packed object is a miss, never wrong bytes.
 * @see ../../../🗜️packed/🧪️tests/🐍️.py */
const base=mkdtempSync(join(tmpdir(),"cas-sync-")),oracle=join(import.meta.dir,"../../../🗜️packed/🧪️tests/🐍️.py"),python=process.platform==="win32"?"python":"python3";
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const sha=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");
const run=(...args:string[]):string=>{const done=spawnSync(python,["-I",oracle,...args],{encoding:"utf8"});if(done.status!==0)throw Error(done.stderr);return done.stdout;};
function content(kind:string,length:number):Buffer{
 if(kind==="repeat")return Buffer.alloc(length,"semio unit\n");
 const parts:Buffer[]=[];let link=Buffer.from("semio-sync");
 for(let at=0;at<length;at+=32){link=createHash("sha256").update(link).digest();parts.push(link);}
 return Buffer.concat(parts).subarray(0,length);
}

for(const [index,vector] of vectors.vectors.entries())test(`a file of the ${vector.name} is kept ${vector.form} and restored byte for byte`,()=>{
 const root=join(base,"v"+index),bytes=content(vector.kind,vector.length),hash=sha(bytes),source=join(base,"s"+index),target=join(base,"t"+index);writeFileSync(source,bytes);
 expect(putCasFileSyncV1(root,source,undefined,()=>vector.sharesVolume)).toEqual({hash,size:bytes.length});
 const raw=casObjectPathV1(root,hash),packed=vector.form==="packed";
 expect([existsSync(raw),existsSync(casPackedPathV1(raw))]).toEqual([!packed,packed]);
 expect(hasCasObjectSyncV1(root,hash)).toBe(true);
 expect(sha(readCasObjectSyncV1(root,hash)!)).toBe(hash);
 expect(restoreCasObjectSyncV1(root,hash,target)).toBe(true);
 expect(sha(readFileSync(target))).toBe(hash);
 if(packed){expect(JSON.parse(run("read",casPackedPathV1(raw)))).toEqual({sha256:hash,declared:bytes.length,length:bytes.length});expect(statSync(casPackedPathV1(raw)).size).toBeLessThan(bytes.length);}
 expect(putCasFileSyncV1(root,source,undefined,()=>true)).toEqual({hash,size:bytes.length});
 expect(putCasObjectSyncV1(root,bytes)).toBe(hash);
 expect([existsSync(raw),existsSync(casPackedPathV1(raw))]).toEqual([!packed,packed]);
});

test("an object another program packed is restored",()=>{
 const root=join(base,"foreign"),seed=join(base,"foreign-seed"),bytes=content("repeat",20000),hash=sha(bytes);writeFileSync(seed,bytes);
 putCasFileSyncV1(root,seed,undefined,()=>false);const packed=casPackedPathV1(casObjectPathV1(root,hash));
 rmSync(packed,{force:true});run("write",seed,packed);
 expect(sha(readCasObjectSyncV1(root,hash)!)).toBe(hash);
});

test("a damaged packed object is a miss and leaves",()=>{
 const root=join(base,"damaged"),source=join(base,"damaged-source"),target=join(base,"damaged-target"),bytes=content("repeat",50000),hash=sha(bytes);writeFileSync(source,bytes);
 putCasFileSyncV1(root,source,undefined,()=>false);const packed=casPackedPathV1(casObjectPathV1(root,hash));
 chmodSync(packed,0o644);truncateSync(packed,20);
 expect(restoreCasObjectSyncV1(root,hash,target)).toBe(false);
 expect(existsSync(target)).toBe(false);
 expect(readCasObjectSyncV1(root,hash)).toBeUndefined();
 expect(hasCasObjectSyncV1(root,hash)).toBe(false);
});

test("no flipped bit, header or stream, ever yields other bytes",()=>{
 const bytes=Buffer.concat([content("repeat",40000),content("noise",20000)]),hash=sha(bytes),packed=packCasBytesSyncV1(bytes)!,path=join(base,"flipped.z");
 for(let index=0;index<256;index++){
  const flipped=Buffer.from(packed),at=index<12?index:12+Math.floor((packed.length-12)*(index-12)/244);flipped[at]!^=1<<(index%8);writeFileSync(path,flipped);
  const read=readCasPackedSyncV1(path,hash);
  if(read!==undefined)expect(sha(read)).toBe(hash);else expect(existsSync(path)).toBe(false);
 }
 writeFileSync(path,packed);expect(readCasPackedSyncV1(path,"0".repeat(64))).toBeUndefined();
});

test("a store that refuses or fails a write throws, and leaves neither an object nor a temporary",()=>{
 const root=join(base,"refused"),source=join(base,"refused-source"),bytes=content("repeat",50000),hash=sha(bytes);writeFileSync(source,bytes);let relieved=0;
 const guard={admitSync(){throw Object.assign(Error("low space"),{code:"ENOSPC"});},account(){throw Error("nothing was stored");},relieve(){relieved++;}} as unknown as NonNullable<Parameters<typeof putCasFileSyncV1>[2]>;
 expect(()=>putCasFileSyncV1(root,source,guard,()=>false)).toThrow("low space");
 expect(hasCasObjectSyncV1(root,hash)).toBe(false);expect(readdirSync(join(root,"v1","t"))).toEqual([]);
 const blocked=join(base,"blocked"),failing={admitSync(){return undefined;},account(){},relieve(){relieved++;}} as unknown as typeof guard;mkdirSync(join(blocked,"v1"),{recursive:true});writeFileSync(join(blocked,"v1","o"),"a file where the objects belong");
 expect(()=>putCasFileSyncV1(blocked,source,failing,()=>false)).toThrow();
 expect(relieved).toBeGreaterThan(0);expect(readdirSync(join(blocked,"v1","t"))).toEqual([]);
 expect(readFileSync(source).equals(bytes)).toBe(true);
});

test("processes that store, restore and evict the same objects at once get the right bytes or a miss",async()=>{
 const root=join(base,"concurrent"),sources=join(base,"concurrent-sources"),scratch=join(base,"concurrent-out");mkdirSync(sources);mkdirSync(scratch);
 for(let index=0;index<8;index++)writeFileSync(join(sources,"unit"+index),Buffer.concat([content("repeat",30000+index),Buffer.from("unit "+index)]));
 const rows=await Promise.all(["a","b","c","evict"].map(role=>new Promise<{exact:number;missed:number;wrong:number}>((accept,reject)=>{
  const child=spawn(process.execPath,[join(import.meta.dir,"👯️concurrent.ts"),root,sources,scratch,role],{stdio:["ignore","pipe","pipe"]});let output="",errors="";
  child.stdout.on("data",chunk=>{output+=chunk;});child.stderr.on("data",chunk=>{errors+=chunk;});child.on("close",code=>code===0?accept(JSON.parse(output)):reject(Error(errors)));
 })));
 expect(rows.reduce((sum,row)=>sum+row.wrong,0)).toBe(0);expect(rows.reduce((sum,row)=>sum+row.exact,0)).toBeGreaterThan(0);
 expect(readdirSync(join(root,"v1","t"))).toEqual([]);
},30000);
