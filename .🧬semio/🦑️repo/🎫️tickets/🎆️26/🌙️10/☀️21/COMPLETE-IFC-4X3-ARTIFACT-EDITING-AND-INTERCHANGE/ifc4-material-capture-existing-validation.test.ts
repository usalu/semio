/** 🧮 Run the unchanged existing response vectors against the virtual postimage. */
import {mock} from "bun:test";
import * as fs from "node:fs";
import {resolve} from "node:path";
import {materialCaptureEdition} from "./ifc4-material-capture-ui.ts";
const rawRead=fs.readFileSync,target=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
let injected=false;
if(process.env.IFC4_MATERIAL_CAPTURE_OVERLAY==="1"){const post=materialCaptureEdition(rawRead(target,"utf8"));mock.module("node:fs",()=>({...fs,readFileSync(path:any,...args:any[]){if(!injected&&typeof path==="string"&&resolve(path)===target){injected=true;return post}return(rawRead as any)(path,...args)}}))}
await import("./ifc4-type-layer-validation.test.ts");
mock.restore();
