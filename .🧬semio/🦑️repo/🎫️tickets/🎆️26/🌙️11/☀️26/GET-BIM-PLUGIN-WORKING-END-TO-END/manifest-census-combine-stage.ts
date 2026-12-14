import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), sha=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex");
const land=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts"));
const patch=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts"));
const tx=patch.readPatchStageV1(root,join(gen,"tx"),land.readLandPolicyV1());tx.verify();tx.verifyInputs(root);
const desc=JSON.parse(readFileSync(join(gen,"tx/patch-stage.json"),"utf8"));
const manifest="🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/limits.rs", tree=join(gen,"ua/tree");
for(const r of desc.files){if(sha(readFileSync(resolve(root,r.path)))!==r.pre || sha(readFileSync(join(tree,r.path)))!==r.pre || sha(tx.changeset.bytes.get(r.path)!)!==r.post)throw Error("image drift: "+r.path);}
if(sha(readFileSync(join(tree,manifest)))!=="bdd11898df29279319a8607ad5654f5ecdefd025089474717e968ada96c61019" || sha(readFileSync(join(gen,"tz/tree",manifest)))!=="9137f9dfe7fb49fd4e1ba62ae00837d80a10fd839b8070dd41ad56da820a4153")throw Error("manifest drift");
for(const r of desc.files)writeFileSync(join(tree,r.path),tx.changeset.bytes.get(r.path)!);
writeFileSync(join(tree,manifest),readFileSync(join(gen,"tz/tree",manifest)));
for(const r of desc.files)if(sha(readFileSync(join(tree,r.path)))!==r.post)throw Error("post drift");
console.log(JSON.stringify({files:desc.files.length+1,source:tx.digest,manifest:"9137f9dfe7fb49fd4e1ba62ae00837d80a10fd839b8070dd41ad56da820a4153",verified:true}));
