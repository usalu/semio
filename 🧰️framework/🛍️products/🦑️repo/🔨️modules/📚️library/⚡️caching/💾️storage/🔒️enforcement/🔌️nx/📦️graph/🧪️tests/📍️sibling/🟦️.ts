/** 📍️ The nx graph places each namespace native image as the host-level sibling `<partition directory>-<hash>` and funds it from the partition journal: placement, refusal of every nested child, the parent's budget and the free-space measure of the sibling.
 * @see ../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧬️schema/🔣️.json */
import{test,expect}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import{tmpdir}from"node:os";
import*as owner from"../../🟦️.ts";
import{nxGraphNativeFundingBytesV1,nxGraphNativeFundingDigestV1,nxGraphNamespaceFundingQuoteV1}from"../../🪙️funding/🟦️.ts";
import policy from"../../🧬️schema/🔣️.json"with{type:"json"};
import{measureNativeImageCommitmentV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
const native=policy.definitions.NativePolicy.const,hex=(letter:string,count:number)=>letter.repeat(count);
const value={version:1 as const,toolingIdentity:hex("f",64),workspaceRoot:process.platform==="win32"?"C:\\workspace":"/workspace",graphIdentity:null,implementationIdentity:hex("e",64)};
const scratch=()=>{const base=realpathSync(mkdtempSync(join(tmpdir(),"nx-sibling-"))),parent=join(base,"b","n"),root=join(parent,"m");mkdirSync(root,{recursive:true});return{base,parent,root,clean:()=>rmSync(base,{recursive:true,force:true})};};
const parentIdentity=JSON.stringify(["linux",1,2,1610612736,"mapping"]);
const funded=(directory:string)=>({id:hex("a",32),owner:native.fundingOwner,kind:"compiler-state" as const,bytes:nxGraphNativeFundingBytesV1,phase:"committed" as const,child:{version:1 as const,allocation:hex("a",32),parentIdentity,directory,filesystemBytes:native.filesystemBytes,maximumPhysicalBytes:native.maximumPhysicalBytes,policySha256:nxGraphNativeFundingDigestV1}});
const request=(directory:string,rows:readonly ReturnType<typeof funded>[],effectiveCapacityBytes:number,childPresent:boolean)=>({effectiveCapacityBytes,state:{version:1 as const,sequence:rows.length,allocations:rows},parentIdentity,childDirectory:directory,childPresent});
test("the native image of a namespace is the host-level sibling of its partition, never a directory below the partition root",()=>{
 const{parent,root,clean}=scratch();try{
  const directory=owner.nxGraphNativeImageDirectoryV1(root,value),shard=basename(directory).slice(basename(parent).length+1);
  expect(dirname(directory)).toBe(dirname(parent));expect(basename(directory)).toBe(basename(parent)+"-"+shard);expect(shard).toMatch(/^[a-f0-9]{40}$/u);expect(directory.startsWith(root)).toBe(false);
  expect(owner.nxGraphNativeDirectoryV1(root,value)).toBe(join(directory,"m"));expect(owner.nxGraphNamespaceDirectoryOfNativeV1(root,directory)).toBe(owner.nxGraphNamespaceDirectoryV1(root,value));
 }finally{clean();}
});
test("a native directory below the partition root or beside a foreign partition names no namespace",()=>{
 const{parent,root,clean}=scratch();try{
  const directory=owner.nxGraphNativeImageDirectoryV1(root,value),shard=basename(directory).slice(basename(parent).length+1);
  for(const nested of[join(root,shard,native.directory),join(root,shard),join(directory,native.directory),join(dirname(parent),"r-"+shard)])expect(()=>owner.nxGraphNamespaceDirectoryOfNativeV1(root,nested)).toThrow("sibling");
 }finally{clean();}
});
test("the partition funds a sibling in its journal: a committed charge is funded, a present unfunded sibling is protected, an absent one is born against the parent's remaining capacity",()=>{
 const{root,clean}=scratch();try{
  const directory=owner.nxGraphNativeImageDirectoryV1(root,value),row=funded(directory),capacity=nxGraphNativeFundingBytesV1*3;
  expect(nxGraphNamespaceFundingQuoteV1(request(directory,[row],capacity,true)).status).toBe("funded");
  expect(nxGraphNamespaceFundingQuoteV1(request(directory,[row],capacity,true)).requestedBytes).toBe(0);
  expect(nxGraphNamespaceFundingQuoteV1(request(directory,[],capacity,true)).status).toBe("protected");
  const born=nxGraphNamespaceFundingQuoteV1(request(directory,[],capacity,false));expect(born).toMatchObject({status:"new",requestedBytes:nxGraphNativeFundingBytesV1,admitted:true});
  const full=nxGraphNamespaceFundingQuoteV1(request(directory,[funded(join(dirname(directory),"n-"+hex("1",40)))],nxGraphNativeFundingBytesV1,false));expect(full).toMatchObject({status:"new",admitted:false});
 }finally{clean();}
});
test("the free-space measure counts a sibling as one host image of its own beside its parent",()=>{
 const{base,parent,root,clean}=scratch();try{
  const bases=join(base,"b"),directory=owner.nxGraphNativeImageDirectoryV1(root,value),receipt=(size:number)=>JSON.stringify({maximumPhysicalBytes:size});
  writeFileSync(join(parent,"fixed.dmg"),"");writeFileSync(join(parent,"image.json"),receipt(1610612736));mkdirSync(directory);writeFileSync(join(directory,"fixed.dmg"),"");writeFileSync(join(directory,"image.json"),receipt(native.maximumPhysicalBytes));
  const rows=measureNativeImageCommitmentV1(bases).rows.map(item=>item.id).sort();expect(rows).toEqual(["n",basename(directory)].sort());
 }finally{clean();}
});
