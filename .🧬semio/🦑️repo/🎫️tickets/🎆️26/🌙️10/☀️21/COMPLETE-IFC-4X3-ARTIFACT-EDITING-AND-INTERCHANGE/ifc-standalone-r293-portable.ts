/** 🌡️ Preserves native Celsius and Kelvin unit identities in the IFC4 temperature editor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {celsiusRelease} from "./ifc4-celsius-release.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-native-celsius";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
for(const [file,expected] of [
  ["ifc4-celsius-release.ts","96fe057758b8c1d24d9e3c74ea5423b76cb5b64e01c6c892edf592b71a73d24c"],
  ["ifc4-celsius-release-plan.json","fafe84d30057e27b9b30995b7a163be6a9a5ce74e99702aab09508ddd29f7e5a"],
] as const)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),expected,file);
const result=celsiusRelease();
assert.equal(result.removals.size,0);
assert.equal(result.updates.size,4);
export const updates=new Map([...result.updates].map(([file,source])=>[resolve(file),source]));
export const plan=[...updates].map(([file,source])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(source),bytes:Buffer.byteLength(source)}));
