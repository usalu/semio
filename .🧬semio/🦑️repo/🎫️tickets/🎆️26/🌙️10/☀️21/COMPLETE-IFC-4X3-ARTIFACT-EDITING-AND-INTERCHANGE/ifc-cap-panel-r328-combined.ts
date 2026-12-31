/** 🧩 Composes the isolated planar-face panel with the R328 virtual sources. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as base from "./ifc-standalone-r328-combined.ts";
import * as panel from "./ifc-cap-panel-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype"),app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
const updates=new Map([...base.updates,...panel.updates]);
updates.set(app,panel.applyCapPanelApp(base.updates.get(app)??readFileSync(app,"utf8")));
updates.set(html,panel.applyCapPanelHtml(base.updates.get(html)??readFileSync(html,"utf8")));
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
const plan=[...updates].map(([file,next])=>{let before:string|null;try{before=hash(readFileSync(file,"utf8"));}catch{before=null;}return{file:relative(process.cwd(),file),before,after:hash(next),bytes:Buffer.byteLength(next)};});
assert.equal(updates.size,plan.length);
if(import.meta.main)await standaloneReleaseCommand({app,html,build,scope:"ifc-advanced-cap-r328",updates,plan,planFile:"ifc-standalone-r8330-plan.json"});
