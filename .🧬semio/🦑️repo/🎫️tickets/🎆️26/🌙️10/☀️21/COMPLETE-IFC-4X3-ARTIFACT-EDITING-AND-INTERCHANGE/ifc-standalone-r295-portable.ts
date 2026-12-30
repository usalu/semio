/** 🎡 Freezes native indexed sweep geometry and both preview entry points. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {sweptIndexedUpdates} from "./ifc-swept-indexed-overlay.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-indexed-sweeps";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=sweptIndexedUpdates();
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
