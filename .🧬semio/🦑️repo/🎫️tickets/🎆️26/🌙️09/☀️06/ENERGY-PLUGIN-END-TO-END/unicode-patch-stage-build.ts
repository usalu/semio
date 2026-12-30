import {createTwoFilesPatch} from "diff";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/";
const files=[base+"🩹️patch/🟦️.ts",base+"🟦️.ts"],old=await Promise.all(files.map(p=>Bun.file(p).text())),out=[...old];
function one(i:number,a:string,b:string){if(out[i].split(a).length!==2)throw Error("anchor "+i+" "+a);out[i]=out[i].replace(a,b)}
one(0,'import {applyToolingPatchImagesV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts";','import {applyToolingPatchImagesV1,assertToolingPatchV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts";\nimport toolingSchema from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🧬️schema/🔣️.json" with {type:"json"};');
one(0,' const patch=new TextDecoder("utf-8",{fatal:true}).decode(patchBytes),source=new Map<string,Uint8Array>(),rows=new Map<string,FileRow>();let total=0;',' const patch=new TextDecoder("utf-8",{fatal:true}).decode(patchBytes),source=new Map<string,Uint8Array>(),rows=new Map<string,FileRow>();let total=0;\n const sdk=toolingSchema.definitions.Protocol.const;if(patchBytes.byteLength>sdk.maximumBytes)throw Error("SDK patch input byte ceiling exceeded");assertToolingPatchV1(patch);');
one(0,' if(sections.size!==desc.files.length||desc.files.some(row=>!sections.has(row.path))||desc.files.length>policy.limits.maximumEntries)throw Error("patch file set changed");',' if(sections.size!==desc.files.length||desc.files.some(row=>!sections.has(row.path))||desc.files.length>policy.limits.maximumEntries||sections.size>sdk.maximumFiles)throw Error("patch file set changed");');
one(0,'if(total>maximum||landHashV1(bytes)!==row.pre)throw Error("source preimage changed");rows.set(row.path,row);source.set(row.path,bytes);','if(total>maximum||bytes.byteLength>sdk.maximumBytes||landHashV1(bytes)!==row.pre)throw Error("source preimage changed");rows.set(row.path,row);source.set(row.path,bytes);');
one(0,' const output=applyToolingPatchImagesV1(source,patch);if(output.size!==rows.size||[...output.values()].reduce((sum,bytes)=>sum+bytes.byteLength,0)>policy.limits.maximumBytes)throw Error("patch file set or size changed");',` const aliases=new Map<string,string>(),aliasedSource=new Map<string,Uint8Array>();
 for(let i=0;i<lines.length;i++)if(lines[i]!.startsWith("diff --git ")){
  const path=lines[i]!.slice("diff --git a/".length).split(" b/")[0]!,alias="stage"+aliases.size;
  if(!rows.has(path)||aliases.has(alias))throw Error("patch alias binding changed");
  aliases.set(alias,path);aliasedSource.set(alias,source.get(path)!);
  lines[i]="diff --git a/"+alias+" b/"+alias;lines[i+1]="--- a/"+alias;lines[i+2]="+++ b/"+alias;
 }
 const output=new Map<string,Uint8Array>();for(const [alias,bytes] of applyToolingPatchImagesV1(aliasedSource,lines.join("\\n"))){const path=aliases.get(alias);if(!path||output.has(path))throw Error("patch alias output changed");output.set(path,bytes);}
 if(output.size!==rows.size||[...output.values()].reduce((sum,bytes)=>sum+bytes.byteLength,0)>policy.limits.maximumBytes)throw Error("patch file set or size changed");`);
one(1,' const overlay=stageOverlayPathV1(ports.overlayBase??landOverlayBaseV1(request.root,request.environment),directory,patch.changeset.stage.lane,ports.rule),release=stageOverlayLockV1(overlay);',` const overlay=stageOverlayPathV1(ports.overlayBase??landOverlayBaseV1(request.root,request.environment),directory,patch.changeset.stage.lane,ports.rule);
 for(const path of [...patch.changeset.entries.map(entry=>entry.path),...patch.inputPaths])if(landPathV1(overlay,overlay,path,policy)!==path)throw Error("patch overlay path changed");
 const release=stageOverlayLockV1(overlay);`);
let diff="";for(let i=0;i<files.length;i++)diff+=createTwoFilesPatch("a/"+files[i],"b/"+files[i],old[i],out[i],"","",{context:3});await Bun.write(new URL("./unicode-patch-stage.patch",import.meta.url),diff);
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");for(let i=0;i<files.length;i++)console.log(JSON.stringify({path:files[i],pre:sha(old[i]),post:sha(out[i])}));
