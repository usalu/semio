import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import type {RustPolicyV1} from "../../🟦️.ts";

/** 🚪️ The live or overlay door that owns one local Cargo invocation. */
export type RustDoorV1=Readonly<{kind:"live"|"overlay";cwd:string;root:string;identity:string}>;
const rules=policy as RustPolicyV1;
if(rules.version!==1)throw Error("rust-change-policy-invalid");

/** 🚪️ Chooses the door of a local run: the warm `live` door of `root` when its sealed implementation store exists and the overlay is another folder, else the `overlay` itself (cold boot of the tool in the overlay root, 10+ minutes on a loaded host); `SEMIO_LAND_RUST_DOOR=overlay` forces the latter. The identity is the list of the digests of the sealed snapshots the door runs, so a verdict says which tool judged which sources. */
export function rustDoorV1(input:Readonly<{root:string;overlay:string}>,environment:NodeJS.ProcessEnv=process.env,limits:RustPolicyV1=rules):RustDoorV1{
 const rule=limits.gate.door,store=join(input.root,...rule.store);
 if(environment[rule.variable]==="overlay"||input.root===input.overlay||!existsSync(store))return {kind:"overlay",cwd:input.overlay,root:input.overlay,identity:""};
 const digests:string[]=[];
 try{for(const name of readdirSync(store).sort())try{const row=JSON.parse(readFileSync(join(store,name,rule.pointer),"utf8")) as {digest?:string};if(typeof row.digest==="string")digests.push(row.digest.slice(0,rule.digestCharacters));}catch{}}catch{}
 return {kind:"live",cwd:input.root,root:input.root,identity:digests.join(",")||"unsealed"};
}

