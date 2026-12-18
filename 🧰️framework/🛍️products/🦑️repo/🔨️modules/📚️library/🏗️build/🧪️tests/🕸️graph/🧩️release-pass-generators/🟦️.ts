import{test,expect}from"bun:test";
import{posix}from"node:path";
import corpus from"./🔣️.json";
import{wire,withReleasePipelinePreparation}from"../../../🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs";

/** 🧩️ A release pass target (`metadata.semio.componentPassV1`) depends on the native generators of exactly the component crates below its Cargo workspace; the language-neutral corpus is checked here and by the independent Python model (`🐍️.py`). */
test("a release pass target gets the generators of the component crates below its workspace",()=>{
 wire({coordinates:{buildPath:(path:string)=>posix.normalize(path)},scriptInputs:{},targetPolicy:{},nativeManifests:{nativePreparation:(root:string)=>[{target:`gen:${root}`}]},bootstrap:{}});
 for(const row of corpus.cases){
  const project={name:"play",targets:{pass:{dependsOn:(row as {dependsOn?:string[]}).dependsOn??[],metadata:{semio:{componentPassV1:{version:1,workspace:row.workspace}}}},other:{dependsOn:["keep"]}}};
  if(row.expected===null){expect(()=>withReleasePipelinePreparation(project,"/w",{},row.roots),row.name).toThrow();continue;}
  const output=withReleasePipelinePreparation(project,"/w",{},row.roots);
  expect(output.targets.pass.dependsOn,row.name).toEqual(row.expected);
  expect(output.targets.other.dependsOn,row.name).toEqual(["keep"]);
 }
});
