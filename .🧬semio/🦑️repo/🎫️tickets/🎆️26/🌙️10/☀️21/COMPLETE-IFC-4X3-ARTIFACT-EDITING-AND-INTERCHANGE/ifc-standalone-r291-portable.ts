/** 🔒 Keeps worker snapshot preflight bounded for non-plain result values. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {typedSource} from "./ifc-snapshot-native-typed-overlay.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-bounded-worker-view";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-snapshot-native-typed-overlay.ts"))),"1307253ff197249a20c68a549311dce56794708f8e6c5d64540b28bddc0ff230");
const helper=join(directory,"preview-batches.ts"),source=readFileSync(helper,"utf8");
assert.equal(hash(source),"6f55d91f79f863a7576da25fbfdaa14bbcebbd9df99889f00616ae739f3ef8b0");
const result=typedSource(source);
assert.equal(hash(result),"867e8f7a67e39cb1577e821ce61b73ed6813527a324c3862e909c0fe3850debc");
export const updates=new Map([[helper,result]]);
export const plan=[...updates].map(([file,code])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(source),after:hash(code),bytes:Buffer.byteLength(code)}));
