import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {crc32} from "node:zlib";
import {createHash} from "node:crypto";
import sharp from "sharp";
import {CandidatePagedCommand,type Owner} from "./signed-actor-paging-candidate";
import fixture from "./signed-actor-paging.fixture.json";
import {parseBrowserActorActionRequestV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import {createShardCommandIngressPages} from "@semio-tech/framework-actor/shard-client";

const root=process.cwd();
const {browserActorAppCommandV1}=await import(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts"));
const {encodeAppCommand}=await import(resolve(root,"🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts"));
const {encodePackValue}=await import(resolve(root,"🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const owner=fixture.owner;
const fields={package:{pluginId:"raster"},surface:{appId:"s.raster.raster@1/*#editor",windowKindId:"raster-composite"}} as never;
const windows=new Set(["raster-composite"]);
const sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
async function exactPng(){
 const base=await sharp({create:{width:64,height:64,channels:4,background:{r:17,g:81,b:203,alpha:1}}}).png().toBuffer();
 const extra=351278-base.length,chunk=Buffer.alloc(extra),payload=extra-12;
 if(payload<2)throw Error("PNG fixture too large");chunk.writeUInt32BE(payload,0);chunk.write("tEXt",4,"ascii");chunk[8]=107;chunk[9]=0;chunk.fill(65,10,8+payload);chunk.writeUInt32BE(crc32(chunk.subarray(4,8+payload))>>>0,8+payload);
 const result=Buffer.concat([base.subarray(0,-12),chunk,base.subarray(-12)]);
 if(result.length!==351278)throw Error("PNG length");
 const decoded=await sharp(result).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 if(decoded.info.width!==64||decoded.info.height!==64||decoded.data[0]!==17||decoded.data[1]!==81||decoded.data[2]!==203||decoded.data[3]!==255)throw Error("independent PNG decoding");
 return result;
}
function encode(png:Uint8Array,extra:Record<string,unknown>={}){
 const invocation={address:{owner:{app:{pluginId:"raster",appId:"s.raster.raster@1/*#editor"}},commandId:"paste"},arguments:{fragment:{schema:"semio.clipboard.png.v1",packBytes:png},...extra}};
 return encodeAppCommand({Command:{seq:owner.actionSequence,command:Array.from(encodePackValue(invocation as never)),view_state:Array.from(encodePackValue({} as never))}});
}
function rawRequest(o:Owner,bytes:Uint8Array){const {clientInstanceId,...actionOwner}=o;return {kind:"browser-actor-action",...actionOwner,payload:{kind:"app-command",bytes:Array.from(bytes)}} as const}

/** 🧪️ Simulates a private assembled-input capability; no real actor lease or memory funding is minted. */
class AssembledLoan {
 private readonly identity:Owner;
 private value:Uint8Array|null;
 constructor(source:CandidatePagedCommand,o:Owner,bytes:Uint8Array){this.identity=structuredClone(o);source.begin(o,bytes.length);for(let n=0;n<bytes.length;n+=4096)source.page(o,n,Array.from(bytes.subarray(n,n+4096)));this.value=source.finish(o,sha(bytes));}
 consume(o:Owner):Uint8Array{
  if(!this.value||JSON.stringify(o)!==JSON.stringify(this.identity))throw Error("unissued owner");
  const b=this.value;this.value=null;return b;
 }
}
function candidate(loan:AssembledLoan,o:Owner){
 const assembled=loan.consume(o),request=rawRequest(o,assembled);
 const command=browserActorAppCommandV1(request as never,fields,windows);
 const pages=createShardCommandIngressPages({owner:0n,generation:BigInt(o.activationGeneration),commandIndex:0,commandCount:1,instance:o.instanceId,seq:BigInt(o.actionSequence),command:command.bytes});
 return {assembled,command,pages};
}

test("actual decoder and guest pager accept real 351278-byte PNG only after mock-owned assembly",async()=>{
 const png=await exactPng(),wire=encode(png);
 expect(png.length).toBe(351278);expect(wire.length).toBeGreaterThan(262144);
 expect(()=>parseBrowserActorActionRequestV1(rawRequest(owner,wire))).toThrow();
 const result=candidate(new AssembledLoan(new CandidatePagedCommand(),owner,wire),owner);
 console.log(JSON.stringify({pngBytes:png.length,commandBytes:wire.length,guestPages:result.pages.length}));
 expect(result.command.bytes).toEqual(wire);expect(result.command.surfaceKey).toBe("raster-composite");
 expect(result.pages.length).toBe(Math.ceil(wire.length/4096));
 for(const [index,page] of result.pages.entries()){
  expect(page.cursor.pageIndex).toBe(index);expect(page.cursor.pageCount).toBe(result.pages.length);expect(page.cursor.owner).toBe(0n);expect(page.cursor.generation).toBe(1n);expect(page.cursor.instance).toBe(0);expect(page.cursor.seq).toBe(7n);expect(page.cursor.commandIndex).toBe(0);expect(page.cursor.commandCount).toBe(1);
 }
 expect(Buffer.concat(result.pages.map((p:any)=>Buffer.from(p.bytes)))).toEqual(Buffer.from(wire));
});

test("mock loan refuses foreign owner, reuse, malformed command and unrelated bytes",async()=>{
 const png=await exactPng(),wire=encode(png),foreign={...owner,scope:{...owner.scope,documentId:"other"}};
 const token=new AssembledLoan(new CandidatePagedCommand(),owner,wire);expect(()=>candidate(token,foreign)).toThrow();expect(()=>candidate(token,owner)).not.toThrow();expect(()=>candidate(token,owner)).toThrow();
 const malformed=new Uint8Array([...wire,0]);expect(()=>candidate(new AssembledLoan(new CandidatePagedCommand(),owner,malformed),owner)).toThrow();
 const noncanonical=Uint8Array.from([wire[0]!,wire[1]!|0x80,0,...wire.subarray(2)]);expect(()=>candidate(new AssembledLoan(new CandidatePagedCommand(),owner,noncanonical),owner)).toThrow();
 const extra=encode(png,{unexpected:Uint8Array.of(1)});expect(()=>candidate(new AssembledLoan(new CandidatePagedCommand(),owner,extra),owner)).toThrow();
});
