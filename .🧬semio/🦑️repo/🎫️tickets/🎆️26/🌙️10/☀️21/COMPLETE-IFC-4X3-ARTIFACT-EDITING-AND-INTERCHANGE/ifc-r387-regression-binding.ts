/** 🔏 Binds retained browser journeys to the verified R387 editor package. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {plugin} from "bun";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const directory=import.meta.dirname,site="🗑️generated/batch-solid-auth";
const pin="5779bac266746a3afa544128662346917a5983f76c2c77f51404e247624ba185";
const integrated="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
const packageRoot=resolve(directory,site);
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),packageRoot);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,pin);
await readPinnedStandaloneIfcSite(packageRoot,pin);
type Patch={from:string;to:string;count?:number};
const packages=[
 ["ifc-edited-solid-preview-browser.test.ts","3155047a34a8af81cb90740cf8c1a097c1b412ab1e18c32214bdf0b0dfd45362","edited-solid-auth","146902e6788c57f7a381272fa421971d980f0fff475ef1a8515c2514c77dafc8"],
 ["ifc-planar-line-preview-browser.test.ts","e27f6922f199e240a7b4f7ca867542cd2ac1b09aeca0c101cdd80893eb6fd5bb","line-solid-auth","be5f732cf44781416f13c4498d7a19e9bdef60aaa7e668958cdabb8e87847034"],
 ["ifc-subdivided-planar-preview-browser.test.ts","557e49339d31a83257f0033adf5a8999afc064a5bcdab9356901aad27e60e860","subd-solid-auth","d2d441db97c97f5901ddbd699e97ce4739241c8902ac688748ee71896f54d2c1"],
 ["ifc-face-styled-solid-preview-browser.test.ts","82425b345ff0da40cddea3abeaa8a14aedca10971f3255c22e2583bcf8d96434","face-solid-auth","8442bc0350044034376d64d9b3bd8e56a134845915f4e10302e7162225a57da6"],
 ["ifc-integrated-texture-correction.test.ts","becaf9cb6fd244dda8dd62ed0908b6225df55d8c5dfa633d71d0cddee9d5c55b","integrated-auth",integrated],
] as const;
const bound=new Map<string,{hash:string;patches:Patch[]}>(packages.map(([name,hash,from,oldPin])=>
 [resolve(directory,name),{hash,patches:[{from:"🗑️generated/"+from,to:site},{from:oldPin,to:pin}]}]));
bound.set(resolve(directory,"ifc-integrated-preview-test-binding.ts"),{
 hash:"db0777c66b9f41facc85dc23d686474e42530da44ada664169d8ddb2e8ed2434",
 patches:[{from:integrated,to:pin},{from:"generated/integrated-auth",to:"generated/batch-solid-auth"}],
});
bound.set(resolve(directory,"ifc-r379-solid-replacement-proof.ts"),{
 hash:"d716e6b73d4fa4ade76fc75b3859eb8a03c8b06a0fbed795b1c283b735837e98",
 patches:[{from:'import {integratedCandidate,integratedPin} from "./ifc-integrated-release-evidence.ts";',
  to:"const integratedCandidate="+JSON.stringify(packageRoot)+",integratedPin="+JSON.stringify(pin)+";"}],
});
plugin({name:"authenticated-r387-preview-tests",setup(builder){
 for(const [path,{hash,patches}] of bound){
  const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");
  builder.onLoad({filter},async()=>{
   let source=await Bun.file(path).text();
   assert.equal(createHash("sha256").update(source).digest("hex"),hash,path);
   for(const {from,to,count=1} of patches){
    assert.equal(source.split(from).length-1,count,path);
    source=source.replaceAll(from,()=>to);
   }
   return {contents:source,loader:"ts",resolveDir:directory};
  });
 }
}});
await import("./ifc-r379-solid-replacement-proof.ts");
await import("./ifc-r379-owned-texture-proof.ts");
await import("./ifc-integrated-preview-test-binding.ts");
