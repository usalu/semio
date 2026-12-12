from pathlib import Path
import difflib
root=Path.cwd()
ticket=Path(__file__).parent
path=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/✅️sourcing/🟦️.ts')
before=(root/path).read_text()
old='''/** ✅️ Verifies the exact Sourcing instance bytes and both distinct activation digest framings. */
export async function verifySourcingServeInstanceV1(layout:Pick<ServeInstanceLayoutV1,"variant"|"profile"|"modules"|"activation"|"extensions">,input:Readonly<{sourceModuleRoot:string;sourceExtensionsRoot:string;sourceReceipt:ActivationReceipt;directoryName:(pluginId:string)=>string;fontAsset:string;signal?:AbortSignal}>):Promise<void>{
 const ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],instance=readActivationReceipt(layout.activation),source=input.sourceReceipt,signal=input.signal;
 const exact=(receipt:ActivationReceipt)=>receipt.variant==="sourcing"&&receipt.profile==="prototype"&&receipt.plugins.length===ids.length&&new Set(receipt.plugins.map(row=>row.pluginId)).size===ids.length&&ids.every(id=>receipt.plugins.some(row=>row.pluginId===id));
 if(layout.variant!=="sourcing"||layout.profile!=="prototype"||!exact(source)||!exact(instance))throw Error("Exact Sourcing instance roster required");'''
new='''type InstanceInputV1=Readonly<{sourceModuleRoot:string;sourceExtensionsRoot:string;sourceReceipt:ActivationReceipt;directoryName:(pluginId:string)=>string;fontAsset:string;signal?:AbortSignal}>;
type InstanceLayoutV1=Pick<ServeInstanceLayoutV1,"variant"|"profile"|"modules"|"activation"|"extensions">;
/** ✅️ Verifies the exact selected instance bytes and both activation digest framings. */
export async function verifyServeInstanceV1(layout:InstanceLayoutV1,input:InstanceInputV1):Promise<void>{
 const source=input.sourceReceipt,ids=source.plugins.map(row=>row.pluginId),instance=readActivationReceipt(layout.activation),signal=input.signal;
 const exact=(receipt:ActivationReceipt)=>receipt.variant===layout.variant&&receipt.profile===layout.profile&&ids.length>0&&receipt.plugins.length===ids.length&&new Set(receipt.plugins.map(row=>row.pluginId)).size===ids.length&&ids.every(id=>receipt.plugins.some(row=>row.pluginId===id));
 if(!exact(source)||!exact(instance))throw Error("Exact serve instance roster required");'''
if before.count(old)!=1:raise ValueError('Verifier preimage mismatch')
after=before.replace(old,new,1)
after+='''
/** 🧱️ Preserves the declared complete Sourcing roster before generic verification. */
export function verifySourcingServeInstanceV1(layout:InstanceLayoutV1,input:InstanceInputV1):Promise<void>{
 const ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],rows=input.sourceReceipt.plugins;
 if(layout.variant!=="sourcing"||layout.profile!=="prototype"||rows.length!==ids.length||new Set(rows.map(row=>row.pluginId)).size!==ids.length||!ids.every(id=>rows.some(row=>row.pluginId===id)))throw Error("Exact Sourcing instance roster required");
 return verifyServeInstanceV1(layout,input);
}
'''
(ticket/'browser-successor-verify.patch').write_text(''.join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path))))
print('Staged generic serve-instance verifier; production unchanged.')

