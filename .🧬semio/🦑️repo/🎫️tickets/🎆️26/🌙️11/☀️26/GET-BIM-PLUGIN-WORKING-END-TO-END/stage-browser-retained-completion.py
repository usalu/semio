from pathlib import Path
import difflib
root=Path.cwd()
ticket=Path(__file__).parent
path=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🟦️.ts')
before=(root/path).read_text()
after=before
changes=[
 ('import { readRetainedComponentModelV1 } from "../../../../📦️model/👓️reading/🟦️.ts";','import { readRetainedComponentModelV1,requireRetainedBrowserModelV1,type RetainedBrowserModelV1 } from "../../../../📦️model/👓️reading/🟦️.ts";'),
 ('import { requirePreparedComponentCutV1, requirePreparedComponentCutPlanV1 } from "../✅️held/🟦️.ts";','import { requirePreparedComponentCutV1, requirePreparedComponentCutPlanV1 } from "../✅️held/🟦️.ts";\nimport {requireRetainedBrowserSourceV1,requireRetainedBrowserSourcePlanV1} from "../🔏️retained-browser/🟦️.ts";'),
 ('''/** 🏁️ Publishes a completion only while the exact owned model, browser and receipt remain retained. */
export async function publishPreparedBrowserCompletionV1(work: ComponentModuleWorkV1, model: PublishedComponentModelV1, expectedPin: DescriptorEmitterPinV1 | undefined): Promise<void> {
  requirePublishedComponentModelV1(model, work.control);
  if (!work.preparedCut || !work.target.directoryName) throw Error("Prepared browser component required");
  const cut = requirePreparedComponentCutV1(work.preparedCut, work.invocation, work.control);
  const plan = requirePreparedComponentCutPlanV1(work.preparedCut, work.invocation, work.control, new Set([work.target.pluginId]));''','''/** 🏁️ Publishes a completion while the exact produced model remains retained. */
export function publishPreparedBrowserCompletionV1(work:ComponentModuleWorkV1,model:PublishedComponentModelV1,expectedPin:DescriptorEmitterPinV1|undefined):Promise<void>{
 return publishBrowserCompletionV1(work,{kind:"prepared",model},expectedPin);
}
/** 🏁️ Publishes the same completion from the exact retained model artifact. */
export function publishRetainedBrowserCompletionV1(work:ComponentModuleWorkV1,token:RetainedBrowserModelV1):Promise<void>{
 const held=requireRetainedBrowserModelV1(token,work.invocation,work.control);
 return publishBrowserCompletionV1(work,{kind:"retained",token},held.emitterPin);
}
async function publishBrowserCompletionV1(work:ComponentModuleWorkV1,source:Readonly<{kind:"prepared";model:PublishedComponentModelV1}|{kind:"retained";token:RetainedBrowserModelV1}>,expectedPin:DescriptorEmitterPinV1|undefined):Promise<void>{
  const requireModel=(control:ComponentModuleWorkV1["control"])=>{if(source.kind==="prepared")return requirePublishedComponentModelV1(source.model,control);const held=requireRetainedBrowserModelV1(source.token,work.invocation,control);if(work.retainedBrowserModel!==source.token||work.retainedBrowserSource!==held.source)throw Error("Exact retained browser completion owner required");return {receipt:held.model.receipt,request:held.request,generation:held.generation,emitterPin:held.emitterPin};};
  const requireCut=(control:ComponentModuleWorkV1["control"])=>{if(source.kind==="prepared"){if(!work.preparedCut)throw Error("Prepared cut required");return requirePreparedComponentCutV1(work.preparedCut,work.invocation,control);}if(!work.retainedBrowserSource)throw Error("Retained cut required");return requireRetainedBrowserSourceV1(work.retainedBrowserSource,work.invocation,control);};
  const model=requireModel(work.control);
  if (!work.target.directoryName) throw Error("Browser component directory required");
  const cut = requireCut(work.control);
  const plan = source.kind==="prepared"?requirePreparedComponentCutPlanV1(work.preparedCut!,work.invocation,work.control,new Set([work.target.pluginId])):requireRetainedBrowserSourcePlanV1(work.retainedBrowserSource!,work.invocation,work.control,new Set([work.target.pluginId]));'''),
 ('      requirePublishedComponentModelV1(model, held.control);\n      requirePreparedComponentCutV1(work.preparedCut, work.invocation, held.control);','      requireModel(held.control);\n      requireCut(held.control);')
]
for old,new in changes:
 count=after.count(old)
 if count!=(2 if old.startswith('      requirePublishedComponentModelV1(model') else 1):raise ValueError('Preimage mismatch: '+old[:100]+' '+str(count))
 after=after.replace(old,new)
diff=list(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
test=path.parent/'🧪️tests/🟦️.test.ts'
before=(root/test).read_text()
old='ts.isFunctionDeclaration(node)&&node.name?.text==="publishPreparedBrowserCompletionV1"'
new='ts.isFunctionDeclaration(node)&&["publishPreparedBrowserCompletionV1","publishBrowserCompletionV1"].includes(node.name?.text??"")'
assert before.count(old)==1
after=before.replace(old,new,1).replace('expect(nodes).toHaveLength(4)','expect(nodes).toHaveLength(5)',1)
old='if(value!==model)throw Error("forged model");}'
new='if(value!==model)throw Error("forged model");return model;}'
assert after.count(old)==1
after=after.replace(old,new,1)
diff.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(test),tofile='b/'+str(test)))
(ticket/'browser-retained-completion.patch').write_text(''.join(diff))
print('Staged held-model completion publisher; production unchanged.')

