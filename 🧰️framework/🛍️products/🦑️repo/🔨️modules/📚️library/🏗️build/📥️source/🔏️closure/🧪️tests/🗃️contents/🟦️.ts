import{createHash}from"node:crypto";
import{mkdtempSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{attachBuildSourceClosureContentsV1,buildSourceClosureContentsV1,publishBuildSourceClosureV1,type BuildSourceClosureV1}from"../../🟦️.ts";
import{ContentStoreV1,manifestTextV1}from"../../../../🏛️sealed/🌳️state/🟦️.ts";
import contentSchema from"../../../../🏛️sealed/🌳️state/🧬️schema/🔣️.json"with{type:"json"};

export const contentsVariableV1=contentSchema.definitions.Policy.const.contentsEnvironment;
/** 🗃️ The manifest text and digest of a hand-made file tree, with its contents written into the content store below `directory`: the shape every captured snapshot has, so a loader test hands the loader the manifest and names the store in the environment variable the loader reads.
 * @see ../../../../🏛️sealed/🌳️state/🟦️.ts */
export function manifestOfFilesV1(directory:string,root:string,entry:string,files:Readonly<Record<string,string>>,importsOf:(path:string,body:string)=>Readonly<Record<string,string>>=()=>({})):Readonly<{text:string;sha256:string;environment:Readonly<Record<string,string>>}>{
 const store=new ContentStoreV1(directory),rows=Object.entries(files).map(([path,body])=>{const bytes=Buffer.from(body),sha256=createHash("sha256").update(bytes).digest("hex");store.put(sha256,bytes);return{path,sha256,size:bytes.length,imports:importsOf(path,body)};});
 const text=manifestTextV1({version:1,root,entry,files:rows});
 return{text,sha256:createHash("sha256").update(text).digest("hex"),environment:{[contentSchema.definitions.Policy.const.contentsEnvironment]:directory}};
}

/** 📥️ Publishes the contents of a captured closure into a fresh directory and answers the environment a loader needs to find them. */
export function publishedV1(snapshot:BuildSourceClosureV1):Readonly<Record<string,string>>{
 const directory=mkdtempSync(join(tmpdir(),"contents-"));publishBuildSourceClosureV1(snapshot,directory);
 return{[contentsVariableV1]:directory};
}
/** 🧬️ A closure derived from a captured one by replacing rows, keeping the bytes of the rows that stay and adding those of the new ones. */
export function derivedV1(snapshot:BuildSourceClosureV1,files:BuildSourceClosureV1["files"],added:ReadonlyMap<string,Uint8Array>=new Map()):BuildSourceClosureV1{
 return attachBuildSourceClosureContentsV1({...snapshot,files},new Map([...buildSourceClosureContentsV1(snapshot)!,...added]));
}
