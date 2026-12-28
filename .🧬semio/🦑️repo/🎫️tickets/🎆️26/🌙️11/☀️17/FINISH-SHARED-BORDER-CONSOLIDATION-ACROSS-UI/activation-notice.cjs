const fs=require("fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [scope,entry,ledger,replay,vocabulary,fixture]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📬️artifact-opening/🟠️open-entries/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️replay-refusal/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️replay-refusal/🔣️.json", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🧪️tests/activation.json"].map(f=>fs.readFileSync(f,"utf8"));
const js=source=>ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
const locale={},labels={};
Function("require","exports",js(replay))(()=>({default:JSON.parse(vocabulary)}),locale);
Function("require","exports",js(ledger))(()=>locale,labels);
const start=scope.indexOf("const example = exampleOptionsRef");
const run=scope.slice(start,scope.indexOf("        },",start));
const publish=entry.slice(entry.indexOf("const showTransientNotice = useCallback"),entry.indexOf("  const holdTransientNotice ="));
async function test({language,expected,aborted,diagnostic}){
 let shown=null;
 const error=Error("internal detail"),activation=new AbortController();
 const ports={...labels,activation,uiLocale:language,uiTerminology:{},useCallback:f=>f,transientNoticeIdRef:{current:0},core:{uiLocaleRef:{current:language}},
 dispatch:action=>shown=action.value.message,exampleId:"one",exampleOptionsRef:{current:[]},documentActivationLabel:(_id,_locale,values)=>values.reason,
 holdTransientNotice:()=>undefined,focusedApp:{},buildActiveExampleAction:()=>null,onAction:async()=>{if(diagnostic)return {kind:"refused",diagnostic:{code:"declared"}};if(aborted)activation.abort();throw error},
 settledFaultNoticeV1:()=>({text:"Declared reason"})};
 const execute=Function(...Object.keys(ports),js(publish+";const task=async()=>{"+run+"};")+"return task;")(...Object.values(ports));
 if(diagnostic)await execute();else await assert.rejects(execute(),e=>e===error);
 assert.equal(shown,expected);
}
(async()=>{for(const row of JSON.parse(fixture))await test(row);console.log("Passed local notices, diagnostics and cancellation")})().catch(err=>{process.exitCode=1;console.log(err.message.slice(0,250))});
