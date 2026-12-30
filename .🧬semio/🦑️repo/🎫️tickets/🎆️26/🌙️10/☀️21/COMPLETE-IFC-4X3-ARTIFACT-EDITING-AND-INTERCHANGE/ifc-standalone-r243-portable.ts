/** 📏 Stages exact source-retained IFC2x3 Count measure editing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {countIntegrationUpdates} from "./ifc2x3-count-integration-r242.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-count-edit";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-count-integration-r242.ts"))),"4df6fb9fe1fa081b10d8caa8607f34743aa008e13f8cfd8374553a3a17b2eec9");
const owners = [
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts","a405bed8a0663264968520ff45763bc2ce0ff412fc5d1f49c288cec03c8251a0","5556eae675ede34c3b525024bf66ff93c84dc3c16d3a40e8abaf36d82117f8a2"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/count_2x3.ts",null,"2e238d2605e5a0ca08a83b0fcd16491d3f9573779901770a9c3603c75bb4cf36"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/count_number.ts",null,"cfd806355df43281f282c408e8f74186f3c6c0bc07de56dd14e016544743928f"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts","67a3af661171aa631f77badbda7bb9f756dfe9fc124648cecebde6de9b88ee4f","03df5af87878d47f021e4010421b22cc2406ddf5b245e580f708c78721c5de5e"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts","d5ca1aab505bc30e0fab9961d52fdfc48e3f622683474d8e661e87acee708522","809cca524f036a11174126f8f70b7fe21af733c09cc27a5701478f734edc458f"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts","edebc8b499ccfb5b5339e6d910b9b9be1f148d8ed5077e8e8b61c04628c68f8d","61243e7981bf78c02c4bf097b003be3f2488c778f0e7379262a63bff6ec2c640"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts","8548ed53fb5d0d1057533d13274c5bab4143c9462514550bc76aa8a96cae80c4","5ba56a066372c1f2f361e27a96c4365f635cc53a5e842e02e91923befb0fbd53"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/earlier_property_query.ts","93981e7b2d0f112e226cef52e73ef5b258bd8a465b6eb0580fc70ce66545b11c","6de8ff4e283253b17465934252414f5029e38774c9e37d3c60bb9c7e2a365082"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts","96444ba16a1a96eb78420060e89e481d7324ecd580ce8e5c88cf3050322e1b2b","256c09ea7dd695d10e7cc32e40ff98ac3e476a74e716dd2fae3664f67143d30c"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts","625a7202a7215848e21c5e8bc9c71d2fa8326bd2b85b600f0d1ff7f6669b9e9b","c0fa02d0cab8907a18581e309cc2d09278d81771099141d5608a3092d8e77f94"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts","8abfc4cbfedefd2187e0ebdf1d19781cc0c7fcf3397bda485093492392cc31f1","d07aa6ac3fdfec4665ce2a24f56d18623ceee1172c085e6f1f1bfe940aaa6eff"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts","39e82e421ea7fa3722c73fab1fc14f815a7ac6591c793a6c2a4aced6f6c2c74d","657bff5bc6c60f37dc38e1bb122b802faa4ad41f1a54f144c78b32cb97fd1fb6"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts","1f700a6724a5b42b53a8f163d2b83185aa8864c163b51fd57bd7d0019c240642","ed5d7c3575c212d39c0d4568efcc09f453691d72d74cceeb7237b2ee01951850"]
];
export const updates=countIntegrationUpdates();
assert.equal(updates.size,owners.length);
const pathOf=(path:string)=>relative(process.cwd(),path).split("\\").join("/");
export const plan=[...updates].map(([path,updated])=>{
  const file=pathOf(path),before=existsSync(path)?hash(readFileSync(path)):null,after=hash(updated);
  assert.deepEqual([file,before,after],owners.find(([name])=>name===file));
  return {file,before,after,bytes:Buffer.byteLength(updated)};
});
