type PackedGenerationRowV1=Readonly<{path:string;base:string|null;after:string;bytes:number;executable:boolean;changed:boolean}>;
type PackedGenerationSourceV1=Readonly<{
 roster:()=>readonly string[];
 read:(digest:string,maximum:number)=>Uint8Array;
 verifyUnchangedBase:(path:string,digest:string,executable:boolean,length:number)=>boolean;
 checkCustody:()=>void;
}>;

/** 🧾️ Checks privately borrowed blob contents using the physical stage generation encoding. */
function checkedPackedGenerationV1(root:string,stage:LandStageV1,rows:readonly PackedGenerationRowV1[],source:PackedGenerationSourceV1,expected:string|undefined,limits:LandPolicyV1=rules):LandStageGenerationV1 {
 source.checkCustody();
 if(rows.length>limits.limits.maximumEntries)throw Error("Packed stage entry limit exceeded");
 const snapshot=JSON.parse(JSON.stringify(stage)) as LandStageV1;
 const entries=rows.map(({path,base,after,bytes,executable,changed})=>({path,base,after,bytes,executable,changed}));
 if(validateLandDocumentV1("Stage",snapshot).length)throw Error("Exact stage manifest required");
 const workspace=landStageWorkspaceV1(root);
 if(snapshot.workspace!==workspace||snapshot.after?.length||snapshot.deletes.length)throw Error("Exact independent nondeleting workspace stage required");
 const paths=Object.keys(snapshot.bases).sort();
 if(paths.length>limits.limits.maximumEntries||entries.length!==paths.length)throw Error("Exact bounded stage inventory required");
 const declared=new Map<string,PackedGenerationRowV1>();
 for(const row of entries){
  if(declared.has(row.path)||!Object.hasOwn(snapshot.bases,row.path)||row.base!==snapshot.bases[row.path]||
     !/^[a-f0-9]{64}$/u.test(row.after)||!Number.isSafeInteger(row.bytes)||row.bytes<0||typeof row.executable!=="boolean"||
     row.changed!==(row.base!==row.after))throw Error("Exact packed entry metadata required");
  declared.set(row.path,row);
 }
 const needed=new Set<string>();
 for(const path of paths){
  if(path.includes("\\")||path.split("/").some(part=>part===""||part==="."||part==="..")||landPathV1(root,root,path,limits)!==path)throw Error("Canonical stage path required");
  const row=declared.get(path);if(!row)throw Error("Packed entry missing");
  if(row.changed)needed.add(row.after);
 }
 const roster=source.roster();
 if(new Set(roster).size!==roster.length||roster.length!==needed.size||roster.some(digest=>!needed.has(digest)))throw Error("Exact packed blob roster required");
 const edits:LandGenerationEditV1[]=[];let scanned=0;
 for(const path of paths){
  source.checkCustody();
  const row=declared.get(path)!;
  if(row.bytes>limits.limits.maximumBytes-scanned)throw Error("Packed stage byte limit exceeded");
  scanned+=row.bytes;
  if(!row.changed){
   if(row.base===null||!source.verifyUnchangedBase(path,row.base,row.executable,row.bytes))throw Error("Unchanged source or mode not authenticated");
   continue;
  }
  const borrowed=source.read(row.after,row.bytes);
  if(!(borrowed instanceof Uint8Array)||borrowed.byteLength!==row.bytes)throw Error("Packed payload length mismatch");
  const bytes=Buffer.from(borrowed);
  if(landHashV1(bytes)!==row.after)throw Error("Packed payload digest mismatch");
  edits.push(Object.freeze({path,base:row.base,after:row.after,executable:row.executable,bytes}));
 }
 source.checkCustody();
 if(landStageWorkspaceV1(root)!==workspace)throw Error("Stage workspace changed during capture");
 const payload=edits.map(({path,base,after,executable,bytes})=>[path,base,after,executable,bytes?.length??0]);
 const digest=landHashV1(Buffer.from(JSON.stringify([1,workspace,snapshot.id,snapshot.lane,snapshot.title,paths.map(path=>[path,snapshot.bases[path]]),payload])));
 if(expected!==undefined&&expected!==digest)throw Error("Guarded stage generation does not match the pinned digest");
 return Object.freeze({digest,edits:Object.freeze(edits)});
}
