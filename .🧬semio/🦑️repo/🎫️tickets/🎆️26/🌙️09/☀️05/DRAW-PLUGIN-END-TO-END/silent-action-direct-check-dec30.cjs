const assert = require("node:assert/strict");
const fs = require("node:fs");
const ts = require("typescript");
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
const source = fs.readFileSync(file, "utf8");
const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "dispatchDirectBrowserActorAction");
assert.ok(fn);
const text = fn.getText(tree).replace(/^export\s+/, "");
const js = ts.transpileModule(text, {compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText;
const names = ["undeclaredInteractionFaultV1", "startedTypedOperationV1", "watchOperationStallV1", "operationProgressedV1", "typedOperationFaultError", "settledFaultNoticeV1", "inputActionNotifiesV1", "inputDiagnosticV1", "BrowserActorPublicationUnconfirmedV1", "SemioFaultError", "windowActionInvocation"];
const values = [() => null, start => ({operation:BigInt(start.operationId),operationId:start.operationId,generation:start.generation,generationValue:BigInt(start.generation)}), () => () => {}, () => {}, code => ({fault:{code}}), fault => ({text:fault.code,kind:"error",code:fault.code}), () => false, fault => fault, class extends Error {}, class extends Error {}, () => ({})];
const run = Function(...names, js + "\nreturn dispatchDirectBrowserActorAction;")(...values);
async function test(fault) {
  let callback, observed, detached = 0;
  const actor = {retained:{actions:{watchOperationCompletion(_result, listener){callback=listener;return () => {detached++}},releaseOperationCompletion(){}}}};
  const promise = run({dispatchDirectBrowserActorCommand:async (_actor,_command,_view,_seq,observe) => {observed=observe;return {outcome:"applied",started:{operationId:"7",generation:"3"}}},uiTerminologyRef:{current:"native"},directBrowserActor:actor,targetSession:{instanceId:1,pluginId:"x",app:{}},dispatchViewState:{},action:{action:"viewport",commandAddress:{commandId:"viewport"}},dispatchExtraInstances:[],inputSeq:1,inputOrigin:"gesture",applied:()=>({kind:"applied"}),refuse:(reason,detail)=>({kind:"refused",reason,detail}),refusalReasonForError:error=>({reason:"dispatch-failed",detail:String(error)}),core:{showTransientNotice(){}},propagateFailure:false,operationLifecycle:{lifecycle:{awaitCompletion:true,started(){}},current:()=>true,cancel:async()=>({kind:"applied"})}});
  let done = false; void promise.then(() => {done=true});
  await Promise.resolve(); await Promise.resolve();
  assert.equal(observed,true); assert.equal(done,false); assert.equal(typeof callback,"function");
  callback(fault === undefined ? {} : {fault});
  const value = await promise;
  assert.equal(value.kind, fault === undefined ? "applied" : "refused");
  if (fault !== undefined) assert.equal(value.reason,"dispatch-failed");
  assert.equal(detached,1);
}
(async()=>{await test();await test("app.viewport.invalid");console.log("actual direct-dispatch function: pending, completion, fault and unsubscribe passed with controlled actor");})().catch(error=>{console.error(error);process.exitCode=1});
