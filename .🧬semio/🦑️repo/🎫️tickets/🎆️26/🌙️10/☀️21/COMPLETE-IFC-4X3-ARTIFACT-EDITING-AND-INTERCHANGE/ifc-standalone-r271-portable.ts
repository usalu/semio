import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as protectOpeningDrafts} from "./ifc-opening-drafts-guard-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-opening-protect-drafts";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-opening-drafts-guard-overlay.ts"))),"4254e3be52894dd9e7ce340d8b32ad14f5207de85f6097ede4871af89bcb8c95");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"6c27ed7732cb9b4af608efb1d09ed00a30808ae9783945bcc04344779646cb79");
const after=protectOpeningDrafts(before);
assert.equal(hash(after),"83230e9fcba7d22331ab97c6a9df32277612f7c4998ebc22aca19e34f966bace");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
