/** 🎞️ Authenticates the native rectangular section evaluator before standalone promotion. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {sectioned,rectangularSectionedSource} from "./ifc-rectangular-sectioned-solid-overlay.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-rectangular-sections";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=new Map([[sectioned,rectangularSectionedSource()]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
