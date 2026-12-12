from pathlib import Path
import difflib,os
root=Path.cwd();ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan')
module=base/'🔏️retained-browser/🟦️.ts';reader=base/'🏁️completion/👓️reading/🟦️.ts'
cut=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts')
authority=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts')
plan=base/'🟦️.ts';routing=Path('🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts');control=Path('🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts')
def relative(source,target):
 value=os.path.relpath(target,source.parent);return value if value.startswith('.') else './'+value
if (root/module).exists():raise ValueError('Retained browser module already exists')
text=(ticket/'browser-retained-authority.ts').read_text()
for key,target in [('__CUT__',cut),('__AUTHORITY__',authority),('__PLAN__',plan),('__ROUTING__',routing),('__CONTROL__',control)]:text=text.replace(key,relative(module,target))
changes=list(difflib.unified_diff([],text.splitlines(keepends=True),fromfile='/dev/null',tofile='b/'+str(module)))
before=(root/reader).read_text();after=before
replacements=[
 ('import {requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,type PreparedComponentCutV1} from "../../✅️held/🟦️.ts";',f'import {{requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,type PreparedComponentCutV1}} from "../../✅️held/🟦️.ts";\nimport {{requireRetainedBrowserSourceV1,requireRetainedBrowserSourcePlanV1,type RetainedBrowserSourceV1}} from "{relative(reader,module)}";'),
 ('/** 🔐️ Retains every producer completion, model, browser receipt and browser module for one consumer. */\nexport async function withPreparedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{\n const cut=requirePreparedComponentCutV1(proof,invocation,control),selected=rows.map(row=>row.pluginId),modules=builtPluginModulesRootIn(workspace,"prototype",{version:1,sourceDigest:cut.sourceDigest});', '''type CompletionSourceV1=Readonly<{kind:"prepared";proof:PreparedComponentCutV1}|{kind:"retained";proof:RetainedBrowserSourceV1}>;
/** 🔐️ Retains every producer completion, model, browser receipt and browser module for one prepared consumer. */
export function withPreparedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 return withBrowserCompletionsV1(workspace,invocation,control,{kind:"prepared",proof},rows,body);
}
/** 🔐️ Retains the same verified completion group under a held read-only browser source. */
export function withRetainedBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:RetainedBrowserSourceV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 return withBrowserCompletionsV1(workspace,invocation,control,{kind:"retained",proof},rows,body);
}
async function withBrowserCompletionsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,source:CompletionSourceV1,rows:readonly Row[],body:(group:PreparedBrowserCompletionGroupV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 const requireCut=(phase:ResourceLeaseControl)=>source.kind==="prepared"?requirePreparedComponentCutV1(source.proof,invocation,phase):requireRetainedBrowserSourceV1(source.proof,invocation,phase);
 const cut=requireCut(control),selected=rows.map(row=>row.pluginId),modules=builtPluginModulesRootIn(workspace,"prototype",{version:1,sourceDigest:cut.sourceDigest});'''),
 ('const plan=requirePreparedComponentCutPlanV1(proof,invocation,phase,new Set([row.pluginId])),target=','const plan=source.kind==="prepared"?requirePreparedComponentCutPlanV1(source.proof,invocation,phase,new Set([row.pluginId])):requireRetainedBrowserSourcePlanV1(source.proof,invocation,phase,new Set([row.pluginId])),target='),
 ('const recheck=async()=>{requirePreparedComponentCutV1(proof,invocation,held.control);await held.recheck();requirePreparedComponentCutV1(proof,invocation,held.control);};','const recheck=async()=>{requireCut(held.control);await held.recheck();requireCut(held.control);};')]
for old,new in replacements:
 if after.count(old)!=1:raise ValueError('Preimage mismatch: '+old[:100])
 after=after.replace(old,new,1)
changes.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(reader),tofile='b/'+str(reader)))
test=base/'🏁️completion/🧪️tests/completion-group.test.ts'
before=(root/test).read_text()
old='["requireCompletionRosterV1","withPreparedBrowserCompletionMemberV1","withPreparedBrowserCompletionsV1"]'
new='["requireCompletionRosterV1","withPreparedBrowserCompletionMemberV1","withBrowserCompletionsV1","withPreparedBrowserCompletionsV1"]'
if before.count(old)!=1:raise ValueError('Completion test preimage mismatch')
after=before.replace(old,new,1)
changes.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(test),tofile='b/'+str(test)))
(ticket/'browser-retained-reader.patch').write_text(''.join(changes))
print('Staged read-only retained authority and completion reader; production unchanged.')
