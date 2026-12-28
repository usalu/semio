import {receiveOrOpenScriptProcessInvocationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🟦️.ts";
import {withDescriptorEmitterV1,withDescriptorEmitterTaskV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts";
import {staleDescriptorEmitterInputsV1,staleDescriptorEmitterCargoInputsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts";
import {decodeCargoProvenanceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
await receiveOrOpenScriptProcessInvocationV1(process.env,"ifc-emitter-inspection",async invocation=>{
 const workspace=process.cwd();
 const control=scriptCompilerAdmissionControlV1(invocation,"ifc:inspect-emitter",0);
 await withDescriptorEmitterV1(workspace,invocation,control,emitter=>withDescriptorEmitterTaskV1(emitter,invocation,async tool=>{
  const source=await staleDescriptorEmitterInputsV1(tool.observation,workspace,tool.control.signal,workspace);
  const cargo=await staleDescriptorEmitterCargoInputsV1(decodeCargoProvenanceV1(tool.observation),workspace,tool.compilation,tool.control.signal,workspace);
  const index=tool.compilation.files.get("index.json");
  await tool.recheck(); await tool.compilation.recheck();
  console.log(JSON.stringify({binary:tool.sha256,receipt:tool.compilation.observationSha256,index:index?.sha256,origin:tool.compilation.origin,sourceStale:source.stale,cargoStale:cargo.stale}));
 }));
});
