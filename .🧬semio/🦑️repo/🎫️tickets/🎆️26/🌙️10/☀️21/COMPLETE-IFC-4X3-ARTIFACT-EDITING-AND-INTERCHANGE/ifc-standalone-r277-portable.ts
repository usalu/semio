import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {updates,removals} from "./ifc4-ratio-portable.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-exact-ratio";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export {updates,removals};
assert.equal(hash(readFileSync(app)),"e43924d826d884d3201ebf1d7e2e5d6a13a3c1a5b4fdc3d4d1e4273aa43840c5");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-ratio-portable.ts"))),"615078ea73aa2b9d2afbb936e7f05932a6b33593a888fa2375d3e2e4308a290a");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-ratio-integration-overlay.ts"))),"993acade24ec9dec1e67b3b953299f78db32354a3faa55b78c6b0a848f69da07");
const sourcePins=[
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts",
    "0cdc706a65b7ba20929f484425364dc2cd02ccc1bddb64bd0abb4751381d5b81",
    "cfb07969b8c6962b6e0dbba196f9d3a5ca6307d84daaa1c491acd23e81c380aa"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts",
    "32d823cec98a230e9d7227fcc7be566346ea83dfae94a51b24b9a3235414d98d",
    "e77c60ea86fefc4efa5597cf9e49ca35da9614bcbbf0b21bb17c5b0765bb21ab"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts",
    "05c5e718cc3ba784ac5c2da164f1caa15a26dbebde2750f7c11635b6003b24ba",
    "79390f7e8f091d9beddc8944232bcea835e7e429a3239df2159e1937b4d42bbc"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/normalised_ratio.ts",
    null,
    "6eec7576299cf58cbc961c75a8f35419c5fd6290494f417fa5f03a4860dfa176"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts",
    "cd7923832d40bebba78be64624bfa874a8288df4949b7f3839cad55ec68178a7",
    "d4a10d6dfbb758969674012cb49aa921f5c5a2f0aadc7f70fcb53aea772b29a7"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts",
    "cecf23885754be391637148d133edf916d507774f2b0f2614cd5a1d108de9d0c",
    "2a1ad8d0779b03192fd3b53f5caa9e213b3b024ec76e874c6b06d2fe9b978202"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts",
    "6c1f5cae6cb795a8219de9b86cefd40f297d6ee00757100ae2fb825ec93e50c3",
    "a082ca38ff93932a277e653e56710f988b462a9e2b13a9b5965cd445934db192"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts",
    "8e401039da1af08aa2e6911870cc010eec0a7fe4a78b5db1089e56903d89c889",
    "d3264258d3e2ccc6d6b71d5c7bffbe6e888fd197959c22a3d491568aabed227d"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts",
    "11071e12cc7cde67ed3546c9643dcece594ac66859e22e0c6a2831068b6b9473",
    "e3b4751091d61199d1afc39eb61294ee357c5b5aa6895357f8e4995c1b56a555"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts",
    "580d489d781f701a42a17dd060f8571e90b0d64ff9a01eafca22bbf0e411122b",
    "af780be6f210a31b739f5a19ebaa1972c593b96354021b51367838b247292346"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/numeric-source.ts",
    null,
    "9ee2a4a25f762d84c07ba85011b23cadd5bc49459a4f7260eb81af461017d4c4"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/count-source.ts",
    "644ddb6972398613332813a6ba47d6edc155b72e3100bb9c8d8c645e72504a89",
    null
  ]
] as readonly (readonly [string,string|null,string|null])[];
assert.equal(updates.size,11);
assert.equal(removals.size,1);
export const plan=sourcePins.map(([file,before,after])=>{
 const path=resolve(file);
 assert.equal(existsSync(path)?hash(readFileSync(path)):null,before,file);
 const text=updates.get(path);
 if(after===null)assert.equal(removals.get(path),before,file);
 else assert.equal(hash(text!),after,file);
 return {file,before,after,bytes:text===undefined?0:Buffer.byteLength(text)};
});
