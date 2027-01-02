import assert from "node:assert/strict";
import {readFile,lstat,mkdtemp,writeFile,link,rm} from "node:fs/promises";
import {dirname,join} from "node:path";
import Ajv from "ajv";
const folder=import.meta.dirname,g=join(folder,"🗑️generated"),objects=join(g,"sheet-objects"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const selectedPin="9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69",sourcePin="94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const rows=[
 ["🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts","f97ecc089a559ac1cd7f16d82848391147f4de0a40894a2f7978e3e3580a0d5b","b7abd5426d21cb7b9ca5888261dda360d92ae9d505622b34b994a6d8e3f74a4b"],
 ["🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🌐️published-page/🟦️.ts","5b72c26ff52dcbbc58a074d6d8becabf7cfb497d52d57520d4ae66d0399e7738","23abb2be468af4c845e5d8cf1bc5b372240cd2671892f5ce959e70230f3490e2"],
 ["🧰️framework/📦️packages/🟦️typescript/🖼️assets/🌐️published-page/🟦️.ts","62f7bdda3a1a9fd6bbc53950b6782a9dc49fb19cc67a95be244e830dcf700fd1","0968c5dd02c21197fdb2964790ec3a580e4dbdfa29d3203be798a37deec3b492"],
 ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧩️catalog/🟦️.ts","2a880ce8762e82d086c1aa28b66b84378e4574a2e525c4e15c658eccd7b745f3","577fe2fa1566ff966629bacec7cc0e51308a427d38db00d3f9adf26663c9623d"],
 ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️renderer-boot/🟦️.ts","097d2e0e5ed5d92276c270184059f504b0f99957a8089c525333b641fa0e7140","355ff13ef5b57a270967abee7d53f788a97128307091ff01be7ebca04d3c27a8"],
 ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts","bb2b75297e34353bc063571e59129faa33a521bcc9002ca0e04cb5bb13449bea","ea8f6523d97c4d95a0d578e93c14b0cfc01257d48e35907d1a685105e2885316"],
] as const;
const pinned=async(p:string,h:string)=>{const b=await readFile(p);assert.equal(sha(b),h,p);return b};
const selected=JSON.parse((await pinned(join(g,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"),selectedPin)).toString());
const source=JSON.parse((await pinned(join(g,"bim-candidate-source-1625.json"),sourcePin)).toString());
const schema=JSON.parse((await pinned(join(folder,"bim-source-layer-review.schema.json"),"f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536")).toString());
const valid=new Ajv().compile(schema);assert.ok(valid(selected),JSON.stringify(valid.errors));assert.equal(selected.changes.length,110);
const previous=[["bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json","8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],["bim-dxf-mounted-cancel-merged.json","5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],["bim-dxf-history-limit-layer-review.json","4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],["bim-ifc-header-preview-shared-layer-review.json","05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],["bim-tooling-projection-layer-review.json","10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"]] as const;
for(const [name,pin] of previous){const path=join((await lstat(join(g,name)).then(()=>true,()=>false))?g:folder,name),review=JSON.parse((await pinned(path,pin)).toString());for(const [target] of rows)assert.ok(!review.changes.some((row:any)=>row.path===target),"Overlapping ancestor "+target)}
for(const row of selected.changes){assert.equal(row.source,"object");const p=join(objects,row.after);assert.ok((await lstat(p)).isFile());await pinned(p,row.after)}
const single=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,after)};
const outputs:Buffer[]=[];
for(const [index,[path,before,livePin]] of rows.entries()){
 assert.ok(Buffer.byteLength(join(source.root,path))<=256);assert.ok(!selected.changes.some((row:any)=>row.path===path));
 const base=(await pinned(join(source.root,path),before)).toString(),live=(await pinned(join(process.cwd(),path),livePin)).toString();
 let next=live;
 if(index===3){
  next=single(base,'import type { PluginCatalogAdmissionV1 }','import { publishedModuleUrl } from "@semio-tech/framework/assets/published-page";\nimport type { PluginCatalogAdmissionV1 }');
  next=single(next,'const rows = admission.admit(input, control), catalog = admission.catalogOf(rows);','const rows = admission.admit(input, control), provided = admission.catalogOf(rows);\n  const catalog = { ...provided,\n    moduleUrl: (pluginId: string) => publishedModuleUrl(provided.moduleUrl(pluginId)),\n    extensionModuleUrl: (pluginId: string) => publishedModuleUrl(provided.extensionModuleUrl(pluginId)),\n  };');
 }
 if(index===5){
  next=single(base,'import { publishedPageUrl } from "@semio-tech/framework/assets/published-page";','import { publishedModuleUrl } from "@semio-tech/framework/assets/published-page";');
  next=single(next,'moduleUrl = publishedPageUrl(moduleUrl);','moduleUrl = publishedModuleUrl(moduleUrl);');
  assert.equal(sha(next),"8610e6274ee37855b3708bc983001b793baf80041f24d3b392324ba94a813f69");
 }
 outputs.push(Buffer.from(next));
}
async function publish(path:string,bytes:Uint8Array){
 assert.ok(Buffer.byteLength(path)<=256);const temp=await mkdtemp(join(dirname(path),"u-"));
 try{const p=join(temp,"x");await writeFile(p,bytes,{flag:"wx"});try{await link(p,path)}catch(e){if((e as NodeJS.ErrnoException).code!=="EEXIST")throw e;await pinned(path,sha(bytes))}}finally{await rm(temp,{recursive:true,force:true})}
}
const additions=rows.map(([path,before],i)=>({stage:"host",path,before,after:sha(outputs[i]!),source:"object"}));
for(const bytes of outputs)await publish(join(objects,sha(bytes)),bytes);
const alternatePin="a40ad4caaac7f3a36cb4c3fec855811c0e4cb60b9deead08b1affd193c322f09";
const alternate=JSON.parse((await pinned(join(g,"bim-unselected-lturn-storey-a40ad4caaac7f3a36cb4.json"),alternatePin)).toString());
assert.ok(valid(alternate),JSON.stringify(valid.errors));assert.equal(alternate.changes.length,117);
for(const row of alternate.changes){assert.equal(row.source,"object");await pinned(join(objects,row.after),row.after)}
for(const [target] of rows)assert.ok(!alternate.changes.some((row:any)=>row.path===target),"Overlapping alternate "+target);
for(const [parent,parentPin,label] of [[selected,selectedPin,"ifc"],[alternate,alternatePin,"lturn"]] as const){
 const review={schema:parent.schema,changes:[...parent.changes,...additions]};
 assert.ok(valid(review),JSON.stringify(valid.errors));assert.equal(review.changes.length,parent.changes.length+6);
 const bytes=Buffer.from(JSON.stringify(review,null,2)+"\n"),pin=sha(bytes),path=join(g,"bim-route-"+label+"-"+pin.slice(0,20)+".json");
 await publish(path,bytes);
 console.log(JSON.stringify({path,pin,parent:parentPin,source:sourcePin,rows:review.changes.length,additions,selected:false}));
}
