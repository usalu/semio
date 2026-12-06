import{readFileSync,writeFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{isAbsolute,join,resolve}from"node:path";
import{readScriptProcessJsonV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/📥️json/🟦️.ts";

/** 📦️ Names one stable renderer product without issuing physical custody. */
export function rendererWasmPublicationV1(productsRoot:string,value:unknown):Readonly<{directory:string;owner:string}>{
 const request=readScriptProcessJsonV1(value);if(!request||typeof request!=="object"||Array.isArray(request))throw Error("Closed renderer publication request required");const row=request as Record<string,unknown>,owner=row.owner,mode=row.mode,digest=row.sourceDigest,keys=Object.keys(row).sort().join(",");
 if(!isAbsolute(productsRoot)||resolve(productsRoot)!==productsRoot||!(keys==="mode,owner,version"||keys==="mode,owner,sourceDigest,version")||row.version!==1||typeof owner!=="string"||!owner||owner.length>192||/[\\:\u0000-\u001f]/.test(owner)||owner.split("/").some(part=>!part||part==="."||part==="..")||Buffer.from(owner).toString("utf8")!==owner||(mode!=="prototype"&&mode!=="release")||(keys.includes("sourceDigest")&&(typeof digest!=="string"||!/^[a-f0-9]{64}$/.test(digest))))throw Error("Canonical renderer owner and mode required");
 const directory=join(productsRoot,"renderer",createHash("sha256").update(owner).digest("hex").slice(0,20),mode,...digest?["cut",digest as string]:[],"wasm");if(directory.length>224)throw Error("Renderer publication path capacity exceeded");return Object.freeze({directory,owner:"wgpu-renderer:"+mode});
}

/** 🧾️ Retains the exact captured Cargo observation in the renderer-owned receipt directory. */
export function retainRendererCompilerObservationV1(path:string,observation:string,expected:string):Readonly<{path:string;sha256:string}>{
 if(!isAbsolute(path)||resolve(path)!==path||path.length>256||createHash("sha256").update(observation).digest("hex")!==expected)throw Error("Exact captured renderer compiler observation required");
 writeFileSync(path,observation,{flag:"wx"});
 if(createHash("sha256").update(readFileSync(path)).digest("hex")!==expected)throw Error("Retained renderer compiler observation changed");
 return Object.freeze({path,sha256:expected});
}
