import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {resolveDiskWatermarksV1} from "../../../🧹️disk-watermark/🟦️.ts";
import {createSnapshotDiskGuardV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};

const workspace="/fixture-workspace",base="/fixture-snapshot",totalBytes=256*1024**3,hard=resolveDiskWatermarksV1({platform:process.platform,totalBytes}).hardBytes;
const facts=(partition:string,headroom:number|null)=>headroom===null?undefined:{partition,totalBytes,freeBytes:hard+headroom};
const refuse=(kind:string,path?:string):never=>{throw Error(kind+(path?":"+path:""));};

test("capture guard agrees with a SQLite volume and in-flight byte oracle",()=>{
 using db=new Database(":memory:");for(const row of rows){const oracle=db.query<{accepted:number},[number|null,number|null,number]>("select coalesce(min(?1,?2)>=?3,0) accepted").get(row.workspace,row.snapshot,row.pending)!;expect(Boolean(oracle.accepted)).toBe(row.accepted);const guard=createSnapshotDiskGuardV1(workspace,base,refuse,{measure:path=>facts(path,path===base?row.snapshot:row.workspace),now:()=>0});if(row.accepted)expect(()=>guard(0,row.pending)).not.toThrow();else expect(()=>guard(0,row.pending)).toThrow();}
});

test("capture guard remeasures drops, releases pending bytes and respects host hard state",()=>{
 let headroom=120,at=0;const guard=createSnapshotDiskGuardV1(workspace,base,refuse,{measure:path=>facts(path,headroom),now:()=>at});guard(0,100);guard(100,0);headroom=20;at=60000;expect(()=>guard(100,21)).toThrow("hard-watermark");expect(()=>guard(100,20)).not.toThrow();const blocked=createSnapshotDiskGuardV1(workspace,base,refuse,{measure:path=>facts(path,1000),hostHard:()=>true});expect(()=>blocked(0,0)).toThrow("hard-watermark");
});

test("actual snapshot consults the guard before publishing a refused copy",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const scratch=await mkdtemp(join(generated,"capture-disk-")),live=join(scratch,"w"),environment={SEMIO_LAND_CACHE:scratch,SEMIO_LANGUAGE:"en"};
 try{await mkdir(live);await writeFile(join(live,"source"),"source bytes");const snapshotBase=checkoutSnapshotBaseV1(live,environment),guard=createSnapshotDiskGuardV1(live,snapshotBase,refuse,{measure:path=>facts(path,0)});await expect(captureCheckoutSnapshotV1({workspace:live,state:join(scratch,"m"),environment,entries:["source"],settle:false,observation:{settleMilliseconds:0},retention:{minimumFreeBytes:0},guardWrite:guard})).rejects.toThrow("hard-watermark");const entries=await readdir(snapshotBase).catch(()=>[]);expect(entries.filter(name=>name.startsWith(".t")||/^[a-f0-9]{12}$/u.test(name))).toEqual([]);}finally{await rm(scratch,{recursive:true,force:true});}
});
