const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const c="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost";
const load=(file,ports={})=>{
 const out={};
 const src=fs.readFileSync(file,"utf8");
 Function("exports","require",ts.transpileModule(src,{fileName:file,compilerOptions:{target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS}}).outputText)(out,id=>ports[id]??(id.startsWith("react")?require(id):{}));
 return out;
};
const framework=load("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts");
const meta=load(c+"/🧾️meta/🟦️.ts",{"@semio-tech/framework":framework});
const ports={"@semio-tech/framework":framework,"../🧾️meta/🟦️.ts":meta};
const {canvasKeyboardCursorRecordV1}=load(c+"/🎯️keyboard-cursor/🟦️.tsx",ports);
const {canvasGestureFlagsV1}=load(c+"/🧭️navigation/🟦️.ts",ports);
const fx=JSON.parse(fs.readFileSync(c+"/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/meta.json"));
const json=JSON.stringify(fx.layers);
const cursor=canvasKeyboardCursorRecordV1(json),flags=canvasGestureFlagsV1(json);
assert.deepEqual({utility:cursor.utility,running:cursor.drafting,cycle:cursor.cycles,mode:cursor.mode},fx.expected);
assert.equal(flags.running,cursor.drafting);
assert.equal(flags.cycle,cursor.cycles);
for(const [input,expected] of [[json,fx.interaction],["[]",fx.cleared]]){
 const interaction=meta.canvasInteractionV1(input);
 assert.equal(interaction,meta.canvasInteractionV1(input));
 for(const [key,value] of Object.entries(expected))assert.equal(interaction[key],value);
}
console.log("Passed split picture metadata and reset");
const host=c+"/../🏛️ShellHost";
const ledger=load(host+"/🎯️input-ledger/🟦️.ts");
const marks=load(host+"/🧰️tool-choice/🟦️.ts");
const lost=load(c+"/🫥️lost-gesture/🟦️.ts");
const choice=load(host+"/🎯️requested-utility/🙋️author-choice/🟦️.ts",{"../../🧰️tool-choice/🟦️.ts":marks});
const pointer=load(c+"/👆️pointer-lane/🟦️.ts",{
 "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts":ledger,
 "../../🏛️ShellHost/🧰️tool-choice/🟦️.ts":marks,
 "../🫥️lost-gesture/🟦️.ts":lost
});
const releases=JSON.parse(fs.readFileSync(host+"/🎯️requested-utility/🧪️tests/🙋️author-choice/release.json"));
(async()=>{
 for(const r of releases){
  const shell={},target=r.sameShell?shell:{};
  const watch={test:"private"};
  let resume,args;
  const lane=pointer.createCanvasPointerGestureLane((action,input)=>{
   if(action==="canvasPointerDown")return new Promise(resolve=>{resume=resolve});
   if(action==="canvasPointerUp")args={...input};
  },()=>({width:200,height:240}));
  const sample=[2,4,{},6,8];
  const options={width:200,height:240,ctrl:false,shift:false,alt:false,meta:false};
  lane.begin(1,sample,options);
  if(!r.before)choice.noteAuthorUtilityV1(shell,r.owner,10);
  lane.end(sample,{...options,release:marks.nextCanvasInputOrderV1(),watch});
  if(r.before)choice.noteAuthorUtilityV1(shell,r.owner,10);
  assert.equal(args,undefined);
  resume();
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(args[lost.GESTURE_WATCH_V1],watch);
  assert.equal(typeof args[marks.RELEASE_MARK_V1],"number");
  assert.deepEqual(JSON.parse(JSON.stringify(args)),{...options,x:2,y:4,worldX:6,worldY:8,cancelled:false});
  marks.noteCanvasReleaseV1(target,11,args[marks.RELEASE_MARK_V1]);
  assert.equal(choice.utilityAnswerIsOvertakenV1(target,r.answer,11),r.stale);
 }
 console.log("Passed",releases.length,"queued release deliveries, shell and sibling isolation, private watch and wire payload");
})().catch(error=>{console.error(error);process.exitCode=1});
