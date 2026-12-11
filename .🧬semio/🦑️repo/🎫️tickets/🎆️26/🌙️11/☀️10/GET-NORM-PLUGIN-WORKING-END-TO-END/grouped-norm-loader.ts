import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const hashes=["362cd5e27380bf894cc39a2f436152608e55e91be8559f253f91c29b0c0a5220","ac18312318b0844805bc74176a192a7c7a597096f154a4536f4c167e56d5925d"];
const names=["grouped-norm-replay.ts","grouped-norm-verdict.ts"];

/** 🔐️ Loads the verified local release copy when present, otherwise the live ticket modules. */
export async function loadGroupedNormReplayV1(held=join(import.meta.dirname,"🗑️generated/gate")){
 const paths=names.map(name=>join(held,name));
 const contents=await Promise.all(paths.map(async path=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}}));
 const present=contents.some(Boolean);
 if(present&&contents.some((bytes,index)=>!bytes||createHash("sha256").update(bytes).digest("hex")!==hashes[index]))throw Error("Grouped Norm replay held copy failed integrity validation");
 const directory=present?held:import.meta.dirname;
 const core=await import(pathToFileURL(join(directory,names[0]!)).href) as typeof import("./grouped-norm-replay.ts");
 const verdict=await import(pathToFileURL(join(directory,names[1]!)).href) as typeof import("./grouped-norm-verdict.ts");
 return {core,verdict,held:present};
}
