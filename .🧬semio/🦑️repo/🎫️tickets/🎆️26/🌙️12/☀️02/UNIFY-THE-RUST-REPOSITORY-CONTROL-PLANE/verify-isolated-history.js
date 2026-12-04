const fs=await import("node:fs"),path=await import("node:path");
const library="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const base=path.join(library,"⚡️caching/🦀️cargo/🗃️unit-cache");
const schema=JSON.parse(await Bun.file(path.join(base,"🧬️schema/🔣️.json")).text()),policy=schema.definitions.Policy.const,layout=policy.layout;
const history=await Bun.file(path.join(base,"💾️store/history.ts")).text();
const holder=await Bun.file(path.join(library,"🏗️build/🗄️cas/🫂️holders/🟦️.ts")).text();
const store=await Bun.file(path.join(base,"💾️store/🟦️.ts")).text();
function extract(source,header){const start=source.indexOf(header),end=source.indexOf("\n}",start);if(start<0||end<0||source.indexOf(header,start+1)>=0)throw Error("Expected unique authored function "+header);return source.slice(start,end+2).replace(/^export /u,"");}
const code=[extract(history,"export function unitHistoryFilesV1"),extract(history,"export function appendUnitHistoryV1"),
 store.split("\n").find(line=>line.startsWith("const logFiles="))??(()=>{throw Error("Expected authored logFiles");})(),
 extract(holder,"export async function recordCasHolderEvictionV1"),extract(store,"export function readEvictionsV1")].join("\n");
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(code);
const {recordCasHolderEvictionV1,readEvictionsV1}=new Function("schema","policy","layout","appendFileSync","mkdirSync","renameSync","statSync","readFileSync","dirname","join","mkdir","appendFile",compiled+";return {recordCasHolderEvictionV1,readEvictionsV1};")(schema,policy,layout,fs.appendFileSync,fs.mkdirSync,fs.renameSync,fs.statSync,fs.readFileSync,path.dirname,path.join,fs.promises.mkdir,fs.promises.appendFile);
const tmp=fs.mkdtempSync(path.join(process.env.SEMIO_ISOLATED_ROOT,"history-"));
try{
 const file=path.join(tmp,layout.lookups,policy.evictions.file),limit=policy.lookups.maximumFileBytes;fs.mkdirSync(path.dirname(file),{recursive:true});
 const head=JSON.stringify({version:1,atMs:10,pid:1,capacity:1,capacityBytes:2,pad:""});
 const fill=JSON.stringify({version:1,atMs:10,pid:1,capacity:1,capacityBytes:2,pad:"x".repeat(limit-Buffer.byteLength(head)-1)})+"\n";
 fs.writeFileSync(file,fill);const key="a".repeat(64),actor={kind:"unit-cache",evictionLog:file};
 await recordCasHolderEvictionV1(actor,{entries:1,bytes:5,unitKeys:[key],omittedUnitKeys:0},20,"collector");
 await recordCasHolderEvictionV1(actor,{entries:1,bytes:7,unitKeys:[key],omittedUnitKeys:0},30,"collector");
 const previous=path.join(path.dirname(file),"evictions.1.jsonl"),rows=fs.readFileSync(file,"utf8").trim().split("\n").map(JSON.parse),report=readEvictionsV1(tmp);
 if(rows.length!==2||rows.some(r=>r.unitKeys?.[0]!==key)||report.records!==3||report.totals.capacity!==3||report.totals.capacityBytes!==14||report.firstMs!==10||report.lastMs!==30||fs.statSync(previous).size!==limit||fs.statSync(file).size>limit)throw Error("rotation or aggregation mismatch");
 console.log(JSON.stringify({version:1,report,previousBytes:fs.statSync(previous).size,currentBytes:fs.statSync(file).size,isolatedSource:"in-memory canonical holder writer, history and Cargo reader with imports injected"}));
}finally{fs.rmSync(tmp,{recursive:true,force:true});}
