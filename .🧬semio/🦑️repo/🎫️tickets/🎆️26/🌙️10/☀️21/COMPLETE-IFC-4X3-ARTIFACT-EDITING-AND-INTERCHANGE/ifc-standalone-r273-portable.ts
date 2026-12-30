import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {countOwnerUpdates} from "./ifc4-count-owner-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-exact-count";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-count-owner-overlay.ts"))),"579a571a64d6a29c063dbeaca3c5ebacad37636a16e9e8da2a6fa9e59aee0084");
assert.equal(hash(readFileSync(app)),"ffde0704791eaceea724409600ce7c62e949a95c2ea2024b83fc41366a297a90");
export const updates=countOwnerUpdates();
const guards=new Map<string,(string|null)[]>([
 ["name-owner.ts",["963ff02e49d10729bf20406815d32dd71c0fc77e9b609b5bbbc2102dd63efc27","0cdc706a65b7ba20929f484425364dc2cd02ccc1bddb64bd0abb4751381d5b81"]],
 ["edition-worker.ts",["e8f547cf3ad1f6bee20c2fac4f317b3125678df3b042caf34aa71f558005cfea","32d823cec98a230e9d7227fcc7be566346ea83dfae94a51b24b9a3235414d98d"]],
 ["private_label.ts",["79f2472ccaaee2481b288ad2e686a92f807ebff49091aed3305d369dba63ccff","05c5e718cc3ba784ac5c2da164f1caa15a26dbebde2750f7c11635b6003b24ba"]],
 ["count-source.ts",[null,"644ddb6972398613332813a6ba47d6edc155b72e3100bb9c8d8c645e72504a89"]]
]);
assert.equal(updates.size,guards.size);
export const plan=Array.from(updates,([file,text])=>{
 const name=file.split(/[/\\]/u).at(-1)!;
 const expected=guards.get(name);
 assert.ok(expected,file);
 const before=existsSync(file)?hash(readFileSync(file)):null,after=hash(text);
 assert.deepEqual([before,after],expected,file);
 guards.delete(name);
 return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after,bytes:Buffer.byteLength(text)};
});
