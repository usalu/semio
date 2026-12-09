/** 🦶️ Contract: the footprint of a captured plan records every observation with a fingerprint, and the check finds the first observation that moved and nothing else.
 * @see ../🟦️.ts */
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {observedFs} from "../../../👁️observation/🟨️.mjs";
import {withCapturedPlanV1} from "../../🗂️fs/🎬️plan.ts";
import {createFootprintV1,failureFingerprintV1,footprintHoldsV1,footprintTextV1,listingFingerprintV1,realFingerprintV1,statFingerprintV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const directories:string[]=[];
const scratch=(name:string):string=>{const path=mkdtempSync(join(tmpdir(),`fp-${name}-`));directories.push(path);return path;};
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const full=join(root,...path.split("/"));mkdirSync(dirname(full),{recursive:true});writeFileSync(full,text);};
const statOf=(row:{type:string;size:number;mtimeMs:number;mode:number}|null)=>row===null?undefined:{size:row.size,mtimeMs:row.mtimeMs,mode:row.mode,isDirectory:()=>row.type==="d",isFile:()=>row.type==="f",isSymbolicLink:()=>row.type==="l"};
const entryOf=(entry:string|{name:string;type:string})=>typeof entry==="string"?entry:{name:entry.name,isDirectory:()=>entry.type==="d",isFile:()=>entry.type==="f"};

test("the fingerprints equal the table the independent Python oracle computes",()=>{
 for(const row of vectors.stat)expect(statFingerprintV1(statOf(row.input as never) as never),row.name).toBe(row.expect);
 for(const row of vectors.listing)expect(listingFingerprintV1(row.input.map(entryOf) as never),row.name).toBe(row.expect);
 for(const row of vectors.real)expect(realFingerprintV1(row.value,row.root),row.name).toBe(row.expect);
 for(const row of vectors.failure)expect(failureFingerprintV1({code:row.code}),row.name).toBe(row.expect);
});

test("the oracle itself recomputes the committed table",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),"check",join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});

const plan=async(root:string,body:()=>unknown)=>withCapturedPlanV1({cas:createCasStoreV1({root:scratch("cas")}),root,workspace:"w",holder:"h",journalCursor:"c"},async()=>body());

test("a captured plan leaves a footprint that holds on an untouched tree and moves at exactly the observation that changed",async()=>{
 const root=scratch("tree");put(root,"src/a.ts","a\n");put(root,"src/b.ts","b\n");put(root,"unread/x.ts","x\n");put(root,"node_modules/dep/index.js","d\n");
 const captured=await plan(root,()=>{observedFs.readFileSync(join(root,"src/a.ts"));observedFs.readdirSync(join(root,"src"));observedFs.existsSync(join(root,"src/new.ts"));observedFs.statSync(join(root,"src/b.ts"));observedFs.readFileSync(join(root,"node_modules/dep/index.js"));try{observedFs.readFileSync(join(root,"src/missing.ts"));}catch{}});
 const rows=captured.footprint;
 const names=rows.map(row=>row[0]+" "+row[1]);for(const expected of ["exists src/new.ts","file src/a.ts","file src/missing.ts","readdir src","stat src/b.ts"])expect(names).toContain(expected);expect(names.filter(name=>name.includes("node_modules")||name.includes("unread"))).toEqual([]);
 expect((await footprintHoldsV1({root,rows})).held).toBe(true);
 put(root,"unread/y.ts","y\n");put(root,"node_modules/dep/index.js","d2\n");
 expect((await footprintHoldsV1({root,rows})).held,"unobserved paths and live dependency trees never move a footprint").toBe(true);
 const edit=async(path:string,text:string,kind:string)=>{const before=await footprintHoldsV1({root,rows});expect(before.held).toBe(true);put(root,path,text);const after=await footprintHoldsV1({root,rows});expect(after.held,path).toBe(false);expect(after.moved?.kind).toBe(kind);return after;};
 const added=await edit("src/new.ts","n\n","readdir");expect(added.moved?.path).toBe("src");rmSync(join(root,"src/new.ts"));
 await edit("src/a.ts","a is longer now\n","file");
});

test("an edit of the same size is found by its modification time, a re-created missing path by its existence and a changed link target by its real path",async()=>{
 const root=scratch("same");put(root,"a.txt","1111");put(root,"real/one.txt","1\n");put(root,"real/two.txt","2\n");
 if(process.platform!=="win32")symlinkSync(join(root,"real/one.txt"),join(root,"link.txt"));
 const rows=(await plan(root,()=>{observedFs.readFileSync(join(root,"a.txt"));observedFs.existsSync(join(root,"later.txt"));if(process.platform!=="win32")observedFs.realpathSync(join(root,"link.txt"));})).footprint;
 expect((await footprintHoldsV1({root,rows})).held).toBe(true);
 writeFileSync(join(root,"a.txt"),"2222");utimesSync(join(root,"a.txt"),new Date(Date.now()+5000),new Date(Date.now()+5000));
 expect((await footprintHoldsV1({root,rows})).moved).toEqual({kind:"file",path:"a.txt"});
 writeFileSync(join(root,"a.txt"),"1111");
 const rewound=await plan(root,()=>{observedFs.readFileSync(join(root,"a.txt"));observedFs.existsSync(join(root,"later.txt"));if(process.platform!=="win32")observedFs.realpathSync(join(root,"link.txt"));});
 put(root,"later.txt","now\n");
 expect((await footprintHoldsV1({root,rows:rewound.footprint})).moved?.kind).toBe("exists");
 rmSync(join(root,"later.txt"));
 if(process.platform!=="win32"){
  rmSync(join(root,"link.txt"));symlinkSync(join(root,"real/two.txt"),join(root,"link.txt"));
  expect((await footprintHoldsV1({root,rows:rewound.footprint})).moved?.kind).toBe("real");
 }
});

test("the check yields between chunks, stops at the first row that moved and honours the signal",async()=>{
 const root=scratch("chunks"),recorder=createFootprintV1();
 for(let at=0;at<7;at++){put(root,`f${at}.txt`,String(at));recorder.record("exists",`f${at}.txt`,"","1");}
 recorder.record("exists","missing.txt","","1");
 const rows=recorder.rows();let pauses=0;
 const verdict=await footprintHoldsV1({root,rows,chunk:3,yield:async()=>{pauses++;}});
 expect(verdict.held).toBe(false);expect(verdict.moved?.path).toBe("missing.txt");expect(verdict.checked).toBe(rows.findIndex(row=>row[1]==="missing.txt")+1);expect(pauses).toBe(Math.floor((verdict.checked-1)/3));
 const aborted=new AbortController();aborted.abort(new Error("stop"));
 await expect(footprintHoldsV1({root,rows,signal:aborted.signal})).rejects.toThrow("stop");
 expect((await footprintHoldsV1({root,rows:[]})).checked).toBe(0);
});

test("the verdict reads in English and German",()=>{
 expect(footprintTextV1({held:true,checked:3},"en")).toContain("3 observations");
 expect(footprintTextV1({held:true,checked:3},"de")).toContain("3 Beobachtungen");
 expect(footprintTextV1({held:false,checked:1,moved:{kind:"file",path:"a.ts"}},"de")).toContain("a.ts");
});
