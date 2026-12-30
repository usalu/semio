/** 🎛️ Stages native draft confirmation and actual IFC profile naming. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {keepCapturedDraftCurrent} from "./ifc-draft-discard-overlay.ts";
import {profileName,sourceFile,preimage} from "./ifc-profile-name-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-native-draft-blur";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8");
const before=hash(source);
assert.equal(before,"ed015bf45ee2ad09438bbaec35971f4950abce8688cb25b5a9bf99f38108403a");
const draft=keepCapturedDraftCurrent(source);
const profileBefore=readFileSync(sourceFile,"utf8");
assert.equal(hash(profileBefore),preimage);
const profile=profileName(profileBefore);
assert.equal(hash(profile),"9314474a80a9ea2366115be8856e37ad0665c5be5c4c4efb801e4d3fe4799e05");
export const updates=new Map([[app,draft],[sourceFile,profile]]);
export const plan=[...updates].map(([path,body])=>({
  file:relative(process.cwd(),path).split("\\").join("/"),before:path===app?before:preimage,
  after:hash(body),bytes:Buffer.byteLength(body),
}));
