/** 📦 Builds a consistent editor release and its pending-update notice. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as navigation from "./ifc-offline-shell-consistent-navigation-portable.ts";
import {announceOfflineUpdateInLoader,announceOfflineUpdateInMarkup} from "./ifc-offline-update-status-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),html=join(directory,"index.html"),loader=join(directory,"loader.ts");
const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
const oldLoader=readFileSync(loader,"utf8"),oldMarkup=readFileSync(html,"utf8");
assert.equal(digest(oldLoader),"8afe7a877dd13842cc693419dfa161f3e885e9ea2f3a2c105ad692c3a2598cd8");
assert.equal(digest(oldMarkup),"203ee075bb6b9fbd751c0de9e1400fb68c700040fe92a8a6bd98e44b674c5746");
export const updates=new Map([...navigation.updates,[loader,announceOfflineUpdateInLoader(oldLoader)],[html,announceOfflineUpdateInMarkup(oldMarkup)]]);
export const plan=[...updates].map(([file,after])=>({
  file:relative(process.cwd(),file).replaceAll("\\","/"),
  before:existsSync(file)?digest(readFileSync(file,"utf8")):null,after:digest(after),bytes:Buffer.byteLength(after),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html,build:join(directory,"build.ts"),scope:"ifc-standalone-consistent-shell-with-notice-preflight",updates,plan,
  planFile:"ifc-standalone-r8330-plan.json",
});
