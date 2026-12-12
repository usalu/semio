import {open,lstat} from "node:fs/promises";
import {resolve,join} from "node:path";
import {fileURLToPath} from "node:url";
import {Readable} from "node:stream";

export function localGuestFetchV1(root){
 const base=resolve(root),names=["🧾️receipt.json","semio_hub_bim_component.core.wasm","semio_hub_bim_component.core2.wasm","semio_hub_bim_component.core3.wasm"];
 const allowed=new Set(names.map(name=>join(base,name)));
 return async input=>{
  const url=new URL(typeof input==="string"?input:input instanceof URL?input.href:input.url);if(url.protocol!=="file:"||url.hash)throw Error("Only owned guest file URLs are admitted");
  const path=fileURLToPath(url);if(!allowed.has(path))throw Error("Guest file not admitted");
  const prior=await lstat(path,{bigint:true});if(!prior.isFile()||prior.isSymbolicLink())throw Error("Physical guest file required");
  const file=await open(path,"r");try{const current=await file.stat({bigint:true});if(!current.isFile()||current.dev!==prior.dev||current.ino!==prior.ino)throw Error("Guest file changed");
   const stream=file.createReadStream();return new Response(Readable.toWeb(stream),{headers:{"content-type":path.endsWith(".wasm")?"application/wasm":"application/json","content-length":String(current.size)}});
  }catch(error){await file.close();throw error;}
 };
}
