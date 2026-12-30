/** 🪟 Freezes native IFC4 selected-type shared label authoring. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {typeLabelRelease} from "./ifc4-type-label-portable.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-type-label";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=new Map([...typeLabelRelease()].map(([file,contents])=>[resolve(file),contents]));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
