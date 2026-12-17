from pathlib import Path
import difflib, sys
p=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts')
s=p.read_text(); t=s

def change(a,b):
 global t
 assert t.count(a)==1,(a,t.count(a))
 t=t.replace(a,b,1)

change('import {acquireResourceLease,ResourceLeaseTimeoutErrorV1}', 'import {withIssuedResourceOperationV1} from "../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";\nimport {acquireResourceLease,ResourceLeaseTimeoutErrorV1,type ResourceLeaseControl}')
change('async function captureCheckoutSnapshotOwnedV1(request:CheckoutSnapshotRequestV1,holder:string,registered:(id:string)=>void):Promise<CheckoutSnapshotV1>{','type GuardedWriteV1=Readonly<{path:string;base:string;bytes:Uint8Array;executable:boolean}>;\ntype PrivateSourceV1=Readonly<{root:string;writes:readonly GuardedWriteV1[]}>;\nasync function captureCheckoutSnapshotOwnedV1(request:CheckoutSnapshotRequestV1,holder:string,registered:(id:string)=>void,privateSource?:PrivateSourceV1):Promise<CheckoutSnapshotV1>{')
change(' const signal=request.signal??idleSignal;\n const allow=', ' const signal=request.signal??idleSignal,source=privateSource?.root??origin;\n const allow=')
change('  if(path===base||path.startsWith(base+sep))return false;', '  if(!privateSource&&(path===base||path.startsWith(base+sep)))return false;')
change(' const step=request.step,owner=request.owner;', ' const step=privateSource?undefined:request.step,owner=request.owner;')
change(' if(request.fileObserver&&request.fresh!==true&&!request.afterCopy&&!settler&&request.readOnly!==false){', ' if(!privateSource&&request.fileObserver&&request.fresh!==true&&!request.afterCopy&&!settler&&request.readOnly!==false){')
a=t.index('async function captureCheckoutSnapshotOwnedV1('); b=t.index('\nasync function matchesCheckoutDirectories',a)
chunk=t[a:b]
for old,new in [('relative(origin,path)','relative(source,path)'),('dirname(path)===origin','dirname(path)===source'),('readdir(origin)','readdir(source)'),('join(origin,name)','join(source,name)'),('parent!==origin','parent!==source'),('relative(origin,directory)','relative(source,directory)')]:chunk=chunk.replace(old,new)
t=t[:a]+chunk+t[b:]
change('  const leafDirectories=new Set(seenDirectories);', '''  if(privateSource){
   const edits=new Map(privateSource.writes.map(edit=>[edit.path,edit]));
   const replacement=new CheckoutRowTableV1();
   for(const row of table.rows()){
    const edit=edits.get(row.path);
    if(!edit){if(row.kind==="file")replacement.addFile(row.path,row.sha256,row.bytes,row.executable);else replacement.addLink(row.path,row.target);continue;}
    if(row.kind!=="file"||row.sha256!==edit.base)throw Error("Guarded write base mismatch: "+row.path);
    const path=join(stage,...row.path.split("/"));
    if(await hashFileV1(path,row.bytes,signal)!==edit.base)throw Error("Guarded write physical base mismatch: "+row.path);
    await rm(path);
    await writeFile(path,edit.bytes,{flag:"wx",mode:edit.executable?0o755:0o644});
    await chmod(path,edit.executable?0o755:0o644);
    replacement.addFile(row.path,sha256Of(edit.bytes),edit.bytes.byteLength,edit.executable);
    edits.delete(row.path);
   }
   if(edits.size)throw Error("Guarded write outside captured files");
   table=replacement;
  }
  const leafDirectories=new Set(seenDirectories);''')
change('  const {table,seenDirectories,attempts}=await(async()=>{','  let {table,seenDirectories,attempts}=await(async()=>{')
change('export async function withCheckoutSnapshotV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{\n const holder=', 'export async function withCheckoutSnapshotV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{return withCheckoutSnapshotSourceV1(request,body);}\n\nasync function withCheckoutSnapshotSourceV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>,source?:PrivateSourceV1):Promise<T>{\n const holder=')
change('const facts=lstatSync(join(base,id),{bigint:true});ids.set(id,{dev:facts.dev,ino:facts.ino});});','const facts=lstatSync(join(base,id),{bigint:true});ids.set(id,{dev:facts.dev,ino:facts.ino});},source);')
marker='\n\n/** 🏠️ The base that actually holds one generation:'
new='''

/** 🧩 Captures an experimental write-only candidate from a scoped, verified base. */
export async function withGuardedCheckoutWritesV1<T>(request:CheckoutSnapshotRequestV1,control:ResourceLeaseControl,writes:readonly GuardedWriteV1[],body:(candidate:CheckoutSnapshotV1,base:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{
 const names=new Set<string>();
 const retained=writes.map(write=>{
  if(!write.path||write.path.length>256||write.path.includes("\\\\")||write.path.split("/").some(part=>!part||part==="."||part==="..")||names.has(write.path)||!/^[a-f0-9]{64}$/u.test(write.base))throw Error("Invalid guarded write");
  names.add(write.path);
  return Object.freeze({...write,bytes:Uint8Array.from(write.bytes)});
 });
 return withIssuedResourceOperationV1(control,()=>withCheckoutSnapshotV1({...request,signal:control.signal,fresh:true,settle:false,afterCopy:undefined,fileObserver:undefined},async base=>{
  const verify=async()=>{const result=await verifyCheckoutSnapshotV1(base.root,{strictLinks:true,immutableFiles:true,signal:control.signal});if(!result.ok||result.extra.length||result.digest!==base.digest)throw Error("Guarded base verification failed");};
  await verify();
  return withCheckoutSnapshotSourceV1({...request,signal:control.signal,fresh:true,settle:false,afterCopy:undefined,fileObserver:undefined},async candidate=>{await verify();return body(candidate,base);},{root:base.root,writes:retained});
 }));
}
'''
change(marker,new+marker)
if '--source' in sys.argv: sys.stdout.write(t)
else:
 out=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/guarded-owner-write-only.patch')
 out.write_text(''.join(difflib.unified_diff(s.splitlines(True),t.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p))))
