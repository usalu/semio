/** 🔬 Independently reopens and measures the native station edit through WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeStraightSectionedSolid,root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {sourceEdits,stationSourceEdits} from "./ifc-section-station-source-overlay.ts";

const stationFile=resolve(root,"🧪️prototype/section-station-edit.ts");
const contents=await Bun.file(resolve(import.meta.dirname,"ifc-section-station-edit-candidate.ts")).text();
Bun.plugin({name:"station-edit-independent",setup(builder){
  builder.onResolve({filter:/section-station-edit[.]ts$/u},()=>({path:stationFile}));
  builder.onLoad({filter:/(?:section-station-edit|source-edits)[.]ts$/u},({path})=>path===stationFile?{contents,loader:"ts",resolveDir:dirname(path)}:path===sourceEdits?{contents:stationSourceEdits(),loader:"ts",resolveDir:dirname(path)}:null);
}});
const {inspectSectionStationEdit,sectionStationDiff}=await import(pathToFileURL(stationFile).href);
const {parseIfc4x3Step,ifcNumber}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {IfcEditHistory}=await import(pathToFileURL(resolve(root,"🧬️schema/🧬️mutations/🟦️.ts")).href);

const original=await makeStraightSectionedSolid(),snapshot=await parseIfc4x3Step(original);
const proof=await inspectSectionStationEdit(snapshot,16n,13n);
assert.ok(proof);
const history=await IfcEditHistory.create(snapshot,"persistedLocal");
await history.executeAsync({mutation:"applyDiff",diff:sectionStationDiff(proof,[1,11])},history.revision);
const {inspectIfc4x3Source,planIfc4x3SourceHistory,spliceIfc4x3SourceBlob}=await import(pathToFileURL(sourceEdits).href);
const plan=await planIfc4x3SourceHistory(history,{});
assert.ok(plan);
const edits=await inspectIfc4x3Source(original,plan,{},async(name:string,value:any)=>name==="IFCLENGTHMEASURE"&&ifcNumber(value)>=0);
assert.ok(edits);
const output=await spliceIfc4x3SourceBlob(new Blob([original]),original,edits,{});
assert.ok(output);
const saved=await output.text();
assert.equal(saved,original.replace("IFCLENGTHMEASURE(2.),$,$,$,#34","IFCLENGTHMEASURE(1.),$,$,$,#34").replace("IFCLENGTHMEASURE(8.),$,$,$,#34","IFCLENGTHMEASURE(11.),$,$,$,#34"));
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const old=api.OpenModel(new TextEncoder().encode(original)),current=api.OpenModel(new TextEncoder().encode(saved));
try{
  const enumerate=(id:number):number[]=>{
    const ids=api.GetAllLines(id);
    return Array.from({length:ids.size()},(_,i)=>ids.get(i));
  };
  const ids=enumerate(old);
  assert.deepEqual(enumerate(current),ids);
  const nativeChanges=ids.filter(id=>JSON.stringify(api.GetLine(old,id))!==JSON.stringify(api.GetLine(current,id)));
  assert.deepEqual(nativeChanges,[35,36]);
  assert.deepEqual(nativeChanges.map(id=>api.GetLine(current,id).DistanceAlong.value),[1,11]);
  assert.equal(api.GetLine(current,16).GlobalId.value,api.GetLine(old,16).GlobalId.value);
  const mesh=api.GetFlatMesh(current,16);
  assert.equal(mesh.geometries.size(),1);
  const part=mesh.geometries.get(0),native=api.GetGeometry(current,part.geometryExpressID);
  try{
    const points=api.GetVertexArray(native.GetVertexData(),native.GetVertexDataSize()),indices=api.GetIndexArray(native.GetIndexData(),native.GetIndexDataSize()),matrix=part.flatTransformation;
    const vertices:number[][]=[];
    for(let i=0;i<points.length;i+=6){
      const [x,y,z]=points.subarray(i,i+3);
      vertices.push([0,1,2].map(k=>matrix[12+k]+x*matrix[k]+y*matrix[k+4]+z*matrix[k+8]));
    }
    const bounds=[0,1,2].map(axis=>{
      const coordinates=vertices.map(vertex=>vertex[axis]!);
      return [Math.min(...coordinates),Math.max(...coordinates)];
    });
    let signedVolume=0;
    for(let i=0;i<indices.length;i+=3){
      const [a,b,c]=[indices[i],indices[i+1],indices[i+2]].map(index=>vertices[index]!);
      signedVolume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;
    }
    assert.deepEqual(bounds,[[6,16],[1,3],[-9,-5]]);
    assert.ok(Math.abs(Math.abs(signedVolume)-80)<1e-6);
    console.log(JSON.stringify({version:"0.0.81",entities:ids.length,nativeChanges,bounds,volume:Math.abs(signedVolume),sha256:createHash("sha256").update(saved).digest("hex")}));
  }finally{native.delete();}
}finally{api.CloseModel(old);api.CloseModel(current);api.Dispose();}
