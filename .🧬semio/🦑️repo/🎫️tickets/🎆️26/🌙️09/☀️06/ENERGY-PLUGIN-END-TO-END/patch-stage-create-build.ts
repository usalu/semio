import {createTwoFilesPatch} from "diff";
const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/";
const reader=root+"🩹️patch/🟦️.ts",schemaPath=root+"🩹️patch/🧬️schema/🔣️.json",tests=root+"🩹️patch/🧪️tests/🟦️.test.ts",stage=root+"🟦️.ts";
const changes=new Map<string,[string,string]>();
const replace=async(path:string,a:string,b:string)=>{const [old,current]=changes.get(path)??[await Bun.file(path).text(),await Bun.file(path).text()];if(current.split(a).length!==2)throw Error("anchor: "+path+" "+a.slice(0,100));changes.set(path,[old,current.replace(a,b)])};
const original=await Bun.file(schemaPath).text(),schema=JSON.parse(original);
schema.properties.creates={type:"array",maxItems:64,items:{type:"object",additionalProperties:false,required:["path","pre","post","content"],properties:{path:{type:"string",minLength:1,maxLength:256},pre:{type:"null"},post:{type:"string",pattern:"^[0-9a-f]{64}$"},content:{type:"string",minLength:1,maxLength:128,pattern:"^[A-Za-z0-9._-]+$"}}}};
changes.set(schemaPath,[original,JSON.stringify(schema,null,2)+"\n"]);
await replace(reader,"type InputRow=Readonly<{path:string;sha256:string}>;","type InputRow=Readonly<{path:string;sha256:string}>;\ntype CreateRow=Readonly<{path:string;pre:null;post:string;content:string}>;");
await replace(reader,"files:readonly FileRow[];inputs?:readonly InputRow[]","files:readonly FileRow[];inputs?:readonly InputRow[];creates?:readonly CreateRow[]");
const anchor="/** 🧾️ Reads exact bounded patch input into an ordinary in-memory land changeset. */";
await replace(reader,anchor,`/** 🚫️ Refuses an occupied destination and links or non-directories in any existing ancestor. */
export function patchStageAbsentPathV1(root:string,path:string,policy:LandPolicyV1):string {
 if(isAbsolute(path)||path.includes("\\\\")||path.includes(":")||path.split("/").some(part=>!part||part==="."||part==="..")||!path.startsWith("✏️s/")||landPathV1(root,root,path,policy)!==path)throw Error("owned relative source path required");
 let current=realpathSync(root);const parts=path.split("/");
 for(let i=0;i<parts.length;i++){current=join(current,parts[i]!);const entry=lstatSync(current,{throwIfNoEntry:false});if(entry===undefined)break;if(i===parts.length-1||entry.isSymbolicLink()||!entry.isDirectory())throw Error("create destination occupied or linked");}
 return current;
}

`+anchor);
await replace(reader,"verifyInputs:(root:string)=>void}>","verifyInputs:(root:string)=>void;verifyOutput:(root:string)=>void}>");
await replace(reader,"if(rows.size+inputs.length>policy.limits.maximumEntries)","if(rows.size+inputs.length+(desc.creates?.length??0)>policy.limits.maximumEntries)");
const marker=" const output=applyToolingPatchImagesV1(source,patch);";
await replace(reader,marker,` const creates=desc.creates??[],createBytes=new Map<string,Uint8Array>(),contentNames=new Set<string>(["patch-stage.json",desc.patch]);
 for(const row of creates){
  if(damagedNameV1(row.path))throw refuseLandV1("invalid","path.damaged",{path:escapedNameV1(row.path)});
  if(seen.has(row.path)||contentNames.has(row.content))throw Error("duplicate create path or content");seen.add(row.path);contentNames.add(row.content);
  patchStageAbsentPathV1(root,row.path,policy);
  const blob=stableFileV1(join(directory,row.content),maximum,true);total+=blob.length;
  if(total>maximum||landHashV1(blob)!==row.post)throw Error("create postimage changed");createBytes.set(row.path,blob);
 }
`+marker);
await replace(reader,"if(output.size!==rows.size||[...output.values()].reduce((sum,bytes)=>sum+bytes.byteLength,0)>policy.limits.maximumBytes)","if(output.size!==rows.size||[...output.values(),...createBytes.values()].reduce((sum,bytes)=>sum+bytes.byteLength,0)>policy.limits.maximumBytes)");
await replace(reader," entries.sort((a,b)=>a.path.localeCompare(b.path));",` for(const row of creates){const bytes=createBytes.get(row.path)!;output.set(row.path,bytes);bases[row.path]=null;entries.push({path:row.path,op:"write" as const,base:null,after:row.post,area:landAreaOfV1(row.path,policy).area});}
 entries.sort((a,b)=>a.path.localeCompare(b.path));`);
await replace(reader,"const bases:Record<string,string>={},entries=[];","const bases:Record<string,string|null>={},entries=[];");
const verify=" const verify=()=>{for(const row of desc.files)if(landHashV1(stableFileV1(patchStageSourcePathV1(root,row.path,policy),maximum))!==row.pre)throw Error(\"source preimage changed\");verifyInputs(root);};\n return {changeset:{stage,entries,bytes:output},digest:landHashV1(descriptorBytes),verify,inputPaths:inputs.map(row=>row.path),verifyInputs};";
await replace(reader,verify,` const verify=()=>{for(const row of desc.files)if(landHashV1(stableFileV1(patchStageSourcePathV1(root,row.path,policy),maximum))!==row.pre)throw Error("source preimage changed");for(const row of creates){patchStageAbsentPathV1(root,row.path,policy);if(landHashV1(stableFileV1(join(directory,row.content),maximum,true))!==row.post)throw Error("create postimage changed");}verifyInputs(root);};
 const verifyOutput=(sourceRoot:string)=>{for(const row of [...desc.files,...creates])if(landHashV1(stableFileV1(patchStageSourcePathV1(sourceRoot,row.path,policy),maximum))!==row.post)throw Error("overlay postimage changed");};
 return {changeset:{stage,entries,bytes:output},digest:landHashV1(descriptorBytes),verify,inputPaths:inputs.map(row=>row.path),verifyInputs,verifyOutput};`);
await replace(stage,"import {readPatchStageV1} from \"./🩹️patch/🟦️.ts\";","import {readPatchStageV1,patchStageAbsentPathV1,patchStageSourcePathV1} from \"./🩹️patch/🟦️.ts\";");
await replace(stage,"after:()=>Promise<void>=async()=>{}):Readonly<", "after:()=>Promise<void>=async()=>{},beforeWrite:(path:string,base:string|null)=>void=()=>{}):Readonly<");
await replace(stage,"for(const entry of changeset.entries)if(inside(entry.path)){\n    const path=join(overlay,entry.path);\n    if(entry.op===\"write\")landReplaceOverlayFileV1(path,changeset.bytes.get(entry.path)!);else rmSync(path,{force:true});", "for(const entry of changeset.entries)if(inside(entry.path)){\n    const path=join(overlay,entry.path);\n    if(entry.op===\"write\"){beforeWrite(entry.path,entry.base);landReplaceOverlayFileV1(path,changeset.bytes.get(entry.path)!);}else rmSync(path,{force:true});");
await replace(stage,"stageRealFoldersV1(request.root,overlay,patch.changeset,rule,plan,request.signal,notice,request.language,true);","stageRealFoldersV1(request.root,overlay,patch.changeset,rule,plan,request.signal,notice,request.language,true,{},async()=>{},(path,base)=>{patch.verify();if(base===null)patchStageAbsentPathV1(overlay,path,policy);else patchStageSourcePathV1(overlay,path,policy);});");
await replace(stage,"patch.verify();patch.verifyInputs(overlay);","patch.verify();patch.verifyInputs(overlay);patch.verifyOutput(overlay);");
let test=await Bun.file(tests).text();const added=`
test("patch stage creates only absent owned paths and rechecks every authority",()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-create-")),root=join(dir,"root"),stage=join(dir,"stage"),{path,before,after,patch}=fixture;
 try {
  mkdirSync(join(root,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(root,path),before);writeFileSync(join(stage,"input.patch"),patch);
  const content="pub fn action() {}\\n",target="✏️s/new/action.rs";writeFileSync(join(stage,"created.rs"),content);
  const descriptor={version:1,lane:"ifc",patch:"input.patch",patchSha256:hash(patch),files:[{path,pre:hash(before),post:hash(after)}],creates:[{path:target,pre:null,post:hash(content),content:"created.rs"}]};
  const write=()=>writeFileSync(join(stage,"patch-stage.json"),JSON.stringify(descriptor));write();
  expect(applyPatch(before,patch)).toBe(after);const result=readPatchStageV1(root,stage,readLandPolicyV1());
  expect(result.changeset.entries.find(e=>e.path===target)?.base).toBeNull();expect(Buffer.from(result.changeset.bytes.get(target)!).toString()).toBe(content);result.verify();
  mkdirSync(join(root,"✏️s/new"));writeFileSync(join(root,target),"foreign");expect(()=>result.verify()).toThrow();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();rmSync(join(root,target));
  rmSync(join(root,"✏️s/new"),{recursive:true});symlinkSync(join(root,"✏️s"),join(root,"✏️s/new"));expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();rmSync(join(root,"✏️s/new"));
  writeFileSync(join(stage,"created.rs"),"drift");expect(()=>result.verify()).toThrow();writeFileSync(join(stage,"created.rs"),content);
  descriptor.creates[0]!.post=hash("wrong");write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.creates[0]!.post=hash(content);
  descriptor.creates[0]!.path="../escape";write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.creates[0]!.path=path;write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
 } finally {rmSync(dir,{recursive:true,force:true});}
});
`;
changes.set(tests,[test,test+added]);
let patch="";for(const [path,[before,after]] of changes)patch+=createTwoFilesPatch("a/"+path,"b/"+path,before,after);
await Bun.write(import.meta.dir+"/patch-stage-create.patch",patch);console.log(`Prepared ${changes.size} existing paths`);
