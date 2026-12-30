/** 🛤️ Freezes native straight section path and shared exact collinearity sources. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {directrixUpdates} from "./ifc-sectioned-directrix-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-sectioned-directrix";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=directrixUpdates();
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
