export async function restoreDevArtifactStream(p){const before=await Bun.file(p).text();const eol=before.includes("\r\n")?"\r\n":"\n";
let s=before.replaceAll("\r\n","\n");
const anchor="/** 🧾️ Hashes an exact finite descriptor using one fixed buffer and checks its terminal extent. */";
const end=s.indexOf("\n}",s.indexOf(anchor))+2;
if(s.includes("export function visitArtifactBytesV1"))return false;
if(s.split(anchor).length!==2||end<2)throw Error("inventory anchors changed");
const visitor=[
"/** 📏️ Visits a verified file extent in order with one borrowed, reusable chunk buffer. */",
"export function visitArtifactBytesV1(path: string, onLength: (size: number) => void, onBytes: (bytes: Uint8Array) => void, signal?: AbortSignal): Promise<void> {",
" return inspectFile(path,policy.maximumOutputBytes,signal,async(file,size)=>{",
"  onLength(size);",
"  const buffer=Buffer.alloc(Math.min(reading.chunkBytes,size));",
"  let offset=0;",
"  while(offset<size){",
"   signal?.throwIfAborted();",
"   const row=await file.read(buffer,0,Math.min(buffer.length,size-offset),offset);",
"   if(!row.bytesRead)throw Error(\"Artifact shrank\");",
"   onBytes(buffer.subarray(0,row.bytesRead));",
"   offset+=row.bytesRead;",
"  }",
" });",
"}",
"",
anchor,
"export async function fileDigest(path:string,signal?:AbortSignal):Promise<string>{",
" const hash=createHash(\"sha256\");",
" await visitArtifactBytesV1(path,()=>{},bytes=>{hash.update(bytes);},signal);",
" return hash.digest(\"hex\");",
"}"
].join("\n");
s=s.slice(0,s.indexOf(anchor))+visitor+s.slice(end);
if(await Bun.file(p).text()!==before)throw Error("inventory changed during edit");
await Bun.write(p,s.replaceAll("\n",eol));return true;
}
if(import.meta.main)await restoreDevArtifactStream(process.argv[2]);
