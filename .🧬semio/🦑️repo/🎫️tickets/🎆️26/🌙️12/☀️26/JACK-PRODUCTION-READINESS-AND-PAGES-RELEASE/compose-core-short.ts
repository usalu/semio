import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,mkdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

const args=process.argv.slice(2);assert(args.length===0||args.length===1&&args[0]==="--write","use no arguments for a dry proof or --write for a capsule");
const root=resolve("."),ticket=import.meta.dirname,gen=join(ticket,"🗑️generated"),o5=join(gen,"o5"),r=join(gen,"r"),capsule=join(gen,"core-fetch-post-r"),out=join(gen,"core-short");
const worker="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts",cache="🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🟦️.ts",packed="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts",test="🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🧪️tests/abort.test.ts",fixture="🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🧪️tests/🧫️fixtures/abort.json";
const digest=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),read=async(path:string,hash:string)=>{const bytes=await readFile(path);assert.equal(digest(bytes),hash,path);return bytes};
const one=(source:string,from:string,to:string)=>{assert.equal(source.split(from).length,2,"anchor must be unique");return source.replace(from,()=>to)};
const manifest=await read(join(o5,"stage.json"),"768cded78b05aca270269bf83e0e057148a3ab9fff750c8561ff46703289ebd1"),stage=JSON.parse(manifest.toString());
assert.equal(stage.id,"o5");const base=stage.bases[worker];assert.equal(base,"432aea649107fe0d7bb4ab6b926b2d849f6ec1bcb0a4d01b31701f597989587a");
const old=(await read(join(o5,"base",base),base)).toString(),o5worker=(await read(join(o5,"tree",worker),"5d3f0f763c8efca6825e0fb29c11be8c525bacd0f4d022a1fe814c2a2be8daea")).toString();
const workerR=(await read(join(r,"tree",worker),"b53c656d7031f9f7133749a5c64a55287837439666b6416794441e080ff3344d")).toString();
const fetchPin=JSON.parse(await readFile(join(capsule,"pin.json"),"utf8"));assert.equal(fetchPin.schema,"semio.jack.core-fetch-successor-input/v1");assert.equal(fetchPin.stage,"r");assert.equal(fetchPin.base,"485f0913088fec96505ad2180ab1d7dd5a46d94edc545bc49a1b00f2daaae70f");assert.equal(fetchPin.after,"203fb51fdcaaae4193de18d37966eae20179ecaeadad9007995b95cf4427eb8b");
await read(join(r,"tree",fetchPin.path),fetchPin.base);const fetch=await read(join(capsule,"fetch.ts"),fetchPin.after);
const transforms:[[string,string],[string,string],[string,string]]=[
 ["new ShardCoreModules(async (url, grant) => {","new ShardCoreModules(async (url, grant, signal) => {"],
 ["await packedCores.load(url, compile, memoryBytes === undefined ? (bytes) => traceCoreCompile(url, () => WebAssembly.compile(bytes)) : undefined)","await packedCores.load(url, compile, memoryBytes === undefined ? (bytes) => traceCoreCompile(url, () => WebAssembly.compile(bytes)) : undefined, signal)"],
 ["const response = await trackBootDownload(url, fetch(url),", "signal.throwIfAborted();\n  const response = await trackBootDownload(url, fetch(url, { signal }),"],
];
assert.equal(transforms.reduce((s,[from,to])=>one(s,from,to),old),o5worker,"o5 includes unexpected worker changes");
let merged=workerR;for(const [from,to] of transforms.slice(0,2))merged=one(merged,from,to);merged=one(merged,"const response = await trackBootDownload(url, fetchPublishedCoreResponse(url),","signal.throwIfAborted();\n  const response = await trackBootDownload(url, fetchPublishedCoreResponse(url, signal),");
const items=[
 {path:worker,base:digest(workerR),bytes:Buffer.from(merged),file:"worker.ts"},
 {path:fetchPin.path,base:fetchPin.base,bytes:fetch,file:"fetch.ts"},
 {path:cache,base:stage.bases[cache],bytes:await read(join(o5,"tree",cache),"cfdac05d1b9ca4d013acfe77fda62436b1ea0dfd51e5b51a0a74440418152be0"),file:"cache.ts"},
 {path:packed,base:stage.bases[packed],bytes:await read(join(o5,"tree",packed),"02dca6a33395f8740a1c136dac9d58ebed04cffde65e7fa7211dd838b3f9f958"),file:"packed.ts"},
 {path:test,base:null,bytes:await read(join(o5,"tree",test),"2c6bc072435a7dc449cd2673e975bb72ba01fa6093bd9a35b00b417a101800be"),file:"test.ts"},
 {path:fixture,base:null,bytes:await read(join(o5,"tree",fixture),"ce84b65c906ece5e07438122c0e678f3349021ba1c69aaf36f2d5f3a4d994cda"),file:"fixture.json"},
];
assert.equal(new Set(items.map(x=>x.path)).size,items.length);for(const row of items){assert(join(out,row.file).length<=256,"short output path exceeds limit");const live=await readFile(join(root,row.path)).then(digest,(e:any)=>{if(e.code==="ENOENT")return null;throw e});console.log(JSON.stringify({path:row.path,requiredBase:row.base,live,after:digest(row.bytes)}));}
if(args[0]==="--write"){await mkdir(out);for(const row of items)await writeFile(join(out,row.file),row.bytes,{flag:"wx"});await writeFile(join(out,"inventory.json"),JSON.stringify({schema:"semio.jack.core-short/v1",requires:"r",entries:items.map(({path,base,bytes,file})=>({path,base,after:digest(bytes),file}))},null,2)+"\n",{flag:"wx"});console.log("wrote short capsule",out)}
