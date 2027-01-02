import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {stage,stageTest} from "./bim-stage-keyboard-speech.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
const g=join(import.meta.dirname,"🗑️generated"),parentPin="f4f736f961207ab70982";
const parentBytes=readFileSync(join(g,"bim-world-gesture-"+parentPin+".json")),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),parent=JSON.parse(parentBytes.toString()),root=JSON.parse(readFileSync(join(g,"bim-candidate-source-1625.json"),"utf8")).root;
if(sha(parentBytes)!=="f4f736f961207ab70982"+process.argv[2])throw Error("parent pin drift");
const prefix="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/",host=prefix+"🎯️keyboard-cursor/🟦️.tsx",test=prefix+"🧪️tests/🎯️keyboard-cursor/🟦️.ts",dir=prefix+"🧪️tests/🧫️fixtures/🎯️keyboard-cursor/",paths=[host,test,dir+"cursor-speech.json",dir+"cursor-speech.schema.json"];
const layers=repairedSuccessorSourceLayersV1(import.meta.dirname,"749ff7546b695653594ab372aae7f817261c06330c455ab8dec7f3f167cecb75");
for(const layer of [...layers.slice(1,5),layers[6]!]){const data=readFileSync(layer.review);if(sha(data)!==layer.reviewPin)throw Error("prior pin drift");if(JSON.parse(data.toString()).changes.some((x:any)=>paths.includes(x.path)))throw Error("prior overlap")}
if(parent.changes.some((x:any)=>paths.includes(x.path)))throw Error("parent overlap");
const raw=readFileSync(join(root,host),"utf8"),testRaw=readFileSync(join(root,test),"utf8"),after=stage(raw),testAfter=stageTest(testRaw),fixture=readFileSync(join(import.meta.dirname,"bim-keyboard-speech.vectors.json"),"utf8"),schema=readFileSync(join(import.meta.dirname,"bim-keyboard-speech.schema.json"),"utf8");
new Bun.Transpiler({loader:"tsx"}).transformSync(after);new Bun.Transpiler({loader:"ts"}).transformSync(testAfter);
const directory=join(g,"bim-keyboard-speech-stage-v2");mkdirSync(directory);
const rows=[];for(const [path,before,body] of [[host,sha(raw),after],[test,sha(testRaw),testAfter],[paths[2],null,fixture],[paths[3],null,schema]] as const){if(Buffer.byteLength(resolve(path!))>256)throw Error("path too long");if(before===null&&existsSync(join(root,path!)))throw Error("fixture exists");const pin=sha(body);writeFileSync(join(directory,pin),body,{flag:"wx"});rows.push({stage:"host",path,before,after:pin,source:"object"})}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(parentBytes),changes:rows},null,2)+"\n";writeFileSync(join(directory,"review.json"),review,{flag:"wx"});console.log(JSON.stringify({parent:sha(parentBytes),review:sha(review),rows}));
