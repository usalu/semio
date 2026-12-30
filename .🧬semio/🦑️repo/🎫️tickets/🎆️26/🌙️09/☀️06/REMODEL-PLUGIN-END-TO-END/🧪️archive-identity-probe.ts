import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { documentFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
const crc32c = (bytes: Uint8Array) => { let crc=0xffffffff; for(const b of bytes) { crc^=b; for(let i=0;i<8;i++) crc=(crc>>>1)^((crc&1)?0x82f63b78:0); } return (crc^0xffffffff)>>>0; };
const file = readFileSync(process.argv[2]!);
const off = file.subarray(0,8).toString() === "SEMIOAP1" ? 16 : 0;
const size = off ? Number(file.readBigUInt64BE(8)) : file.length;
const archive = decodeDocumentArchiveBytes(file.subarray(off,off+size));
const bytes = archive.parent_spr as Uint8Array;
console.log(JSON.stringify({size:file.length, sha256:createHash("sha256").update(file).digest("hex"),archive:size,pack:archive.parent_pack.length,spr:bytes.length,members:archive.members.length,header:Buffer.from(bytes.subarray(0,32)).toString("hex")}));
if (Buffer.from(bytes.subarray(0,8)).toString("hex") !== "895350520d0a1a0a") throw Error("bad SPR magic");
const view = new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
if (view.getUint32(20,true) !== crc32c(bytes.subarray(0,20))) throw Error("bad SPR header checksum");
const decoder=new TextDecoder("utf-8",{fatal:true});
function scalar(buf:Uint8Array,pos:{at:number}) {let n=0,scale=1;for(let i=0;i<8;i++){if(pos.at>=buf.length)throw Error("truncated varint");const b=buf[pos.at++]!;n+=(b&127)*scale;if(!Number.isSafeInteger(n))throw Error("unsafe varint");if(!(b&128))return n;scale*=128;}throw Error("long varint");}
function text(buf:Uint8Array,pos:{at:number}) {const n=scalar(buf,pos),end=pos.at+n;if(end>buf.length)throw Error("truncated text");const value=decoder.decode(buf.subarray(pos.at,end));pos.at=end;return value;}
let at=32, dict:string[]=[],doc:string|undefined, schema:string|undefined,frames=0;
while(at<bytes.length) {const start=at,pos={at},n=scalar(bytes,pos);at=pos.at;const end=at+n;if(n<2||end+8>bytes.length)throw Error("frame extent");if(view.getUint32(end,true)!==crc32c(bytes.subarray(at,end)))throw Error("frame checksum");if(view.getUint32(end+4,true)!==end+8-start)throw Error("back length");const kind=bytes[at]!,flags=bytes[at+1]!,payload=bytes.subarray(at+2,end);frames++;
 if(kind===3 && doc===undefined) {if(flags&1)throw Error("compressed dictionary");const p={at:0};if(payload[p.at++]!>1)throw Error("dictionary version");const base=scalar(payload,p),count=scalar(payload,p);if(base!==dict.length||count>100000)throw Error("dictionary extent");for(let i=0;i<count;i++)dict.push(text(payload,p));}
 if(kind===1) {if(doc!==undefined||flags&1)throw Error("duplicate/compressed document");const p={at:0};if(payload[p.at++]!>1)throw Error("document version");const id=()=>{const tag=payload[p.at++]!;if(tag===0)return text(payload,p);if(tag===1){const value=dict[scalar(payload,p)];if(value===undefined)throw Error("dictionary index");return value;}if(tag===2){const prefix=dict[scalar(payload,p)],end=p.at+16;if(prefix===undefined||end>payload.length)throw Error("uuid field");const h=Buffer.from(payload.subarray(p.at,end)).toString("hex");p.at=end;return `${prefix}-${h.slice(0,8)}-${h.slice(8,12)}-${h.slice(12,16)}-${h.slice(16,20)}-${h.slice(20)}`;}throw Error("invalid document ID tag");};doc=id();schema=id();if(!doc||!schema)throw Error("empty identity");}
 at=end+8;
}
if(!doc)throw Error("missing document");console.log(JSON.stringify({nativeDocumentId:doc,schema,frames,completeAt:at}));

const canonical=file.subarray(off,off+size), browser=Buffer.from(await documentFileV1({name:"Fixture",schema:"remodeling.scene"},canonical,[]));
const magic=Buffer.from("semio-document\n"), newline=browser.indexOf(10,magic.length);if(!browser.subarray(0,magic.length).equals(magic)||newline<0)throw Error("browser framing");const headerSize=Number(browser.subarray(magic.length,newline).toString("ascii"));const begin=newline+1,header=JSON.parse(browser.subarray(begin,begin+headerSize).toString("utf8"));const start=begin+headerSize;if(header.format!==1||header.archive!==canonical.length||!browser.subarray(start,start+header.archive).equals(canonical))throw Error("browser archive mismatch");console.log(JSON.stringify({syntheticBrowserBytes:browser.length, archiveOffset:start, archiveBytes:header.archive, archiveExact:true}));
