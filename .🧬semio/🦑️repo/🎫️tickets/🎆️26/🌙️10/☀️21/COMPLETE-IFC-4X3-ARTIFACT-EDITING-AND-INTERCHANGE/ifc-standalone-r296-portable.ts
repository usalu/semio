/** 🚈 Freezes native section station editing on verified gradient paths. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {gradientStationUpdates} from "./ifc-gradient-station-overlay.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-gradient-station-authoring";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=gradientStationUpdates();
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
