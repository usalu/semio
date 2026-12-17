import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("function inventoryV1("),end=source.indexOf("\nasync function available(",start);
if(start<0||end<0)throw Error("Actual inventory source required");
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
test("graph inventory separates bounded transport from general entries",()=>{
 for(const row of rows){const entries=row.groups.flatMap(group=>Array.from({length:group.count},(_,i)=>{const h=i.toString(16).padStart(64,"0"),kind=group.kind;return {name:kind==="unknown"?"unknown-"+i:h+(kind==="json"?".json":kind==="gzip-uppercase"?".GZ":".gz"),isFile:()=>kind!=="gzip-directory"};}));let at=0,closed=false;
  const opendirSync=()=>({readSync:()=>entries[at++]??null,closeSync:()=>{closed=true;}}),inventory=Function("protocol","schema","requireNativeStoragePathV1","opendirSync","checkResourceLeaseControl",compiled+";return inventoryV1;")(schema.definitions.Protocol.const,schema,()=>{},opendirSync,()=>{});let kept:string[]|undefined,error:unknown;try{kept=inventory({root:"root"},"directory",{},row.scope);}catch(e){error=e;}
  expect(error===undefined,row.name).toBe(row.accepted);expect(closed,row.name).toBe(true);if(row.accepted){expect(kept!.length,row.name).toBe(row.kept);if(row.scope==="snapshots")expect(kept!.some(name=>/^[a-f0-9]{64}\.gz$/.test(name)),row.name).toBe(false);}else expect(String(error),row.name).toContain("Bounded graph snapshot inventory required");
 }
});

test("real directory entries leave gzip transports untouched and keep unknown links bounded",async()=>{
 const {mkdtempSync,writeFileSync,symlinkSync,existsSync,rmSync,opendirSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"inventory-")),hash="a".repeat(64),other="b".repeat(64);
 try{writeFileSync(join(root,hash+".gz"),"transport");writeFileSync(join(root,hash+".json"),"candidate");writeFileSync(join(root,"retained.ledger"),"ledger");if(process.platform!=="win32")symlinkSync(hash+".gz",join(root,other+".gz"));
  const inventory=Function("protocol","schema","requireNativeStoragePathV1","opendirSync","checkResourceLeaseControl",compiled+";return inventoryV1;")(schema.definitions.Protocol.const,schema,()=>{},opendirSync,()=>{}),names:string[]=inventory({root},root,{},"snapshots");
  expect(names).toContain(hash+".json");expect(names).toContain("retained.ledger");expect(names).not.toContain(hash+".gz");if(process.platform!=="win32")expect(names).toContain(other+".gz");expect(existsSync(join(root,hash+".gz"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
