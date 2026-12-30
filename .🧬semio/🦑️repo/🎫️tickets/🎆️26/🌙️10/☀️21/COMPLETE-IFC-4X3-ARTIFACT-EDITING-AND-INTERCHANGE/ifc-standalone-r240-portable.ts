/** 📏 Stages exact source-retained IFC2x3 positive-length editing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {positiveIntegrationUpdates} from "./ifc2x3-positive-integration.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-positive-length-edit";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-positive-integration.ts"))),"4da5f327f950bc581176868ebb9fb35d2844c12ddfa42fa47c45a6a32c6e9ac7");
const owners = [
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/positive_length_2x3.ts",null,"444ea200c95ed16dcbfe62b2f708662b540b128854cbb8b43affce98bcdff264"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/positive_decimal.ts",null,"ea91cd5549ea7d8f29177fc997b7c6a8c4bded3bdb4dd68e2d080d743fcb7b83"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts","deba028d869e39f7f68db7b1e36c433e8c7b7e626946d84a0e196557b82e9d11","d5ca1aab505bc30e0fab9961d52fdfc48e3f622683474d8e661e87acee708522"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts","4fc8ba839da9e06679a1efaf16549504f3b2efe75cb8ab125f5fdc505f8ad9b3","edebc8b499ccfb5b5339e6d910b9b9be1f148d8ed5077e8e8b61c04628c68f8d"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts","327d62140cdc24e01e9794874a88a80a958bfdaabb38a05e483a49d4d7c0c7ba","8548ed53fb5d0d1057533d13274c5bab4143c9462514550bc76aa8a96cae80c4"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts","fe184f3c960bebda4e65a173759faa6227e8a3a9e6e5b42db9ea912f50a5fa01","67a3af661171aa631f77badbda7bb9f756dfe9fc124648cecebde6de9b88ee4f"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts","047017950354402de7d62c90357fb6ef933ae8f51ad83eee2fc67f0a145b506f","96444ba16a1a96eb78420060e89e481d7324ecd580ce8e5c88cf3050322e1b2b"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts","7899d4f05910b6d36231990405242ea7a2f1b41783d11be1389262d44174689a","f68678eefe979e4e260138eccb62d34f55f7892f43f6b872b672a63da28898fa"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts","53c80dda9af4036c4e2b3ca9c2442177b8b25c477a2fa7198a09a363cb095c61","8abfc4cbfedefd2187e0ebdf1d19781cc0c7fcf3397bda485093492392cc31f1"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts","6132b3e1d406d0e613b834e1b72d87908d03132bc6ba8b80c535ff7b63687cf9","39e82e421ea7fa3722c73fab1fc14f815a7ac6591c793a6c2a4aced6f6c2c74d"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts","3dc24f043f99dbd0fc3fc1a29ca60304016e59beb85b93cfa399aa46a3234777","1f700a6724a5b42b53a8f163d2b83185aa8864c163b51fd57bd7d0019c240642"]
];
export const updates=positiveIntegrationUpdates();
assert.equal(updates.size,owners.length);
const pathOf=(path:string)=>relative(process.cwd(),path).split("\\").join("/");
export const plan=[...updates].map(([path,updated])=>{
  const file=pathOf(path),before=existsSync(path)?hash(readFileSync(path)):null,after=hash(updated);
  assert.deepEqual([file,before,after],owners.find(([name])=>name===file));
  return {file,before,after,bytes:Buffer.byteLength(updated)};
});
