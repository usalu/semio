/** 🔢 Stages earlier IFC4 real edits and viewport focus. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {realNoopUpdates} from "./ifc4-real-noop-overlay.ts";
import {restoreFrameStopFocus} from "./ifc-frame-stop-focus-overlay.ts";
const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-early-real-and-frame-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-real-noop-overlay.ts"))),"cb3871b6ca18861d24ea65dd0cd6139600775a286d0a28744d641b379a9fdb36");
const ownerPins=new Map([
  [
    "723629f55fe8894ee87bf4806b57239b70c07a16c9a2b10d6d93aca299fc0b28",
    "deba028d869e39f7f68db7b1e36c433e8c7b7e626946d84a0e196557b82e9d11"
  ],
  [
    "5f00008ecf63791acc4f6881ec98087adb9059f6354047fcccc3fafacec8f800",
    "327d62140cdc24e01e9794874a88a80a958bfdaabb38a05e483a49d4d7c0c7ba"
  ],
  [
    "8efa74edae68c4c590be9ecf801a44019f87e1c9e059d46e0139f85653676b5c",
    "fe184f3c960bebda4e65a173759faa6227e8a3a9e6e5b42db9ea912f50a5fa01"
  ],
  [
    "aa4d7f0cf9f60767ffe8ddb2d747a56b09e64cc115b802dcbf0a6c0ac55ac444",
    "047017950354402de7d62c90357fb6ef933ae8f51ad83eee2fc67f0a145b506f"
  ],
  [
    "d74c0c063a5aef750c9684b5e5f08cb6b167b4fa6a323a48a91a673e49fa54bc",
    "da63e806fc12705bb6f078f27a5f78318fc6eb57a429985523869980ef006ee0"
  ],
  [
    "9d980b6262d929c5c16f27cc86d59ddd3caf06b73209dcaf191c1460f0ecdc04",
    "53c80dda9af4036c4e2b3ca9c2442177b8b25c477a2fa7198a09a363cb095c61"
  ],
  [
    "6c52a1ee03e91cd73a6891cc19a41c62cb7e15e173250cf504ba6712aca57426",
    "6132b3e1d406d0e613b834e1b72d87908d03132bc6ba8b80c535ff7b63687cf9"
  ],
  [
    "661877cff5d33661cf7681cce37b8a6c232c614e8081ff4dce352365f52bc229",
    "3dc24f043f99dbd0fc3fc1a29ca60304016e59beb85b93cfa399aa46a3234777"
  ],
  [
    "4eded66495e1b90dcde4f3cafee2ed3025f97d8a6fb9a20754d0802a52fa7491",
    "f429d8b4068a9ef69f2ea07e830e345359efab7a5ef71ec18a11ce33ce33a92b"
  ],
  [
    "f274a0823736934952f37709546cb6b90a6ffe2679bb5f6b7a87f2ba4d586238",
    "6ba8981618fa5be1841dbacd3294d899f2b0a2947c05ce3686d1c00313397527"
  ]
]);
export const updates=realNoopUpdates();
assert.equal(updates.size,ownerPins.size);
export const plan=[...updates].map(([path,updated])=>{
  const before=hash(readFileSync(path));
  assert.equal(hash(updated),ownerPins.get(before));
  if(path===app){
    updated=restoreFrameStopFocus(updated);
    assert.equal(hash(updated),"233e253ffce42136ad1fd33aa6bbe92e05bd6cdf8f8dd33f789d644c1065f7ac");
    updates.set(path,updated);
  }
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)};
});
