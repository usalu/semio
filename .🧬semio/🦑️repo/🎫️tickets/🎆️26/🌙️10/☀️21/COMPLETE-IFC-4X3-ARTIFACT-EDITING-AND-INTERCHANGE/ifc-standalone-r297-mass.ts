/** 🏋️ Freezes native IFC4 mass units and scalar editing for the standalone editor. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {massRelease} from "./ifc4-mass-portable.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-native-mass";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=new Map([...massRelease()].map(([file,contents])=>[resolve(file),contents]));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
