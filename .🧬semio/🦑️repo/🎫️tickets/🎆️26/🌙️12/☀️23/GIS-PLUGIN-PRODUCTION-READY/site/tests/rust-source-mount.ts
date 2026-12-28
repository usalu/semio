import {readRustSourceClosureV1} from "../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFile} from "node:fs/promises";
const root=process.cwd(),entry="🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧬️model/🦀️.rs";
await readRustSourceClosureV1([entry],root,[],async p=>{if(p.includes("held"))console.log("read",p);try{return await readFile(p)}catch(e){if(e.code==="ENOENT")return null;throw e;}},undefined,undefined,false);
