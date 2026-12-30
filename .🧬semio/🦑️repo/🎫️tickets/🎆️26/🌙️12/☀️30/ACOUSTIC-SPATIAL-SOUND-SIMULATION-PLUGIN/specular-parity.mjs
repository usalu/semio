import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const dir=dirname(fileURLToPath(import.meta.url));
const web=resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const native=resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs");
const { createSpecularAnalysis }=await import(pathToFileURL(join(web,"specular-analysis.mjs")));
const { createDefaultScene }=await import(pathToFileURL(join(web,"engine.mjs")));
const base=createDefaultScene();
const asym=structuredClone(base);
asym.room.boundaries.left=[0.01,0.1,0.2,0.7,0.99,1];
asym.room.boundaries.floor=[0.01,0.5,0.8,0.7,0.99,1];
asym.receivers[0].position={x:7.1,y:5.2,z:1.9};
const lossless=structuredClone(asym); for(const a of Object.values(lossless.room.boundaries)) a[0]=0;
const absorbed=structuredClone(base); for(const a of Object.values(absorbed.room.boundaries)) a.fill(1);
const high=structuredClone(asym); for(const a of Object.values(high.room.boundaries)) a.fill(0.9999);
const warm=structuredClone(asym); warm.room.temperature=45;
const wet=structuredClone(warm); Object.assign(wet.room,{width:40,relativeHumidity:90,airAbsorption:true});
wet.receivers[0].position.x = 35.1;
const dry=structuredClone(wet); dry.room.relativeHumidity=10;
const directional=structuredClone(asym);
Object.assign(directional.sources[0],{heading:12.5,directivity:"cardioid"});
const turned=structuredClone(directional);
turned.sources[0].heading=-167.5;
const cases=[[base,2],[asym,18],[lossless,18],[absorbed,40],[high,40],[warm,40],[wet,40],[dry,40],[directional,40],[turned,40]];
const numeric=n=>Number.isInteger(n)?n+".0":String(n);
const array=a=>"["+a.map(numeric).join(",")+"]";
const optional=n=>n===null?"None":"Some("+numeric(n)+")";
const metrics=[['clarity50','clarity50'],['clarity80','clarity80'],['definition50','definition50'],['directToReverberant','direct_to_reverberant'],['centreTime','centre_time']];
let code = "#[path="+JSON.stringify(native)+"] mod acoustic;pub use acoustic::*;\nfn near(a:Option<f64>,b:Option<f64>){match(a,b){(Some(a),Some(b))=>assert!((a-b).abs()<=1e-9*b.abs().max(1.0),\"{a} != {b}\"),(None,None)=>(),other=>panic!(\"{other:?}\")}}\n";
for(let i=0;i<cases.length;i++){
  const [scene,order]=cases[i];const job=createSpecularAnalysis({scene,sourceId:scene.sources[0].id,receiverId:scene.receivers[0].id,maxOrder:order});let outcome;do{outcome=job.step()}while(!outcome.result);const expected=outcome.result;
  code+="#[test] fn parity_"+i+"(){let mut scene=default_scene();";
  for(const [index,name] of ['left','right','front','back','floor','ceiling'].entries()) code+="scene.room.boundaries["+index+"]="+array(scene.room.boundaries[name])+";";
  for(const axis of ['x','y','z']) {code+="scene.sources[0].position."+axis+"="+numeric(scene.sources[0].position[axis])+";";code+="scene.receivers[0].position."+axis+"="+numeric(scene.receivers[0].position[axis])+";";}
  code += "scene.sources[0].heading="+numeric(scene.sources[0].heading)+";scene.sources[0].directivity=Directivity::"+(scene.sources[0].directivity==="cardioid"?"Cardioid":"Omni")+";";
  for (const dimension of ["width", "depth", "height"]) {
    code += "scene.room." + dimension + "=" + numeric(scene.room[dimension]) + ";";
  }
  code += "scene.room.temperature="+numeric(scene.room.temperature)+";scene.room.relative_humidity="+numeric(scene.room.relativeHumidity)+";scene.room.air_absorption="+scene.room.airAbsorption+";let result=acoustic::specular::analyze(&scene,\"source-1\",\"receiver-1\","+order+").unwrap();assert_eq!(result.path_count,"+expected.pathCount+");";
  for(const [js,rust] of metrics)code+="near(result.broadband."+rust+","+optional(expected.broadband[js])+");";
  for(let b=0;b<6;b++){code+="assert_eq!(result.bands["+b+"].frequency,"+expected.bands[b].frequency+");";for(const [js,rust] of metrics)code+="near(result.bands["+b+"].metrics."+rust+","+optional(expected.bands[b][js])+");";}
  code+="}\n";
}
const target=join(dir,"🗑️generated");mkdirSync(target,{recursive:true});writeFileSync(join(target,"specular-parity.rs"),code);
