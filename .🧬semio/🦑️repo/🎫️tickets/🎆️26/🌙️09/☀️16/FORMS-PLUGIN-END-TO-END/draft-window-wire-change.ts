await (async function(ticket) {
 const {readFile,mkdir,writeFile}=await import("node:fs/promises");
 const root="🧰️framework/🔨️modules/", wire=root+"🪢️wire-contracts/🟦️.ts", app=root+"🧾️app-channel/", renderer="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
 const proof=root+"🪢️wire-contracts/🪟️window-input-generations/🟦️.ts", frame=app+"🎞️frame-codec/🟦️.ts", reads=app+"🪪️document-reads/🟦️.ts", client=app+"🟦️.ts", sdk="🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts";
 const handle=renderer+"🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts", native=renderer+"🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";
 const paths=[wire,frame,reads,client,sdk,handle,native], before=new Map(await Promise.all(paths.map(async p=>[p,await readFile(p,"utf8")]))), result=new Map(before);
 const single=(s,a,b)=>{if(s.split(a).length!==2)throw Error("Wire source moved near "+a.slice(0,100));return s.replace(a,b);};
 const edit=(p,fn)=>result.set(p,fn(result.get(p)));
 edit(wire,s=>{
   const dependency='import { DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS, type DocumentArchivePack } from "./📦️archive/🟦️.ts";';
   s=single(s,dependency,dependency+'\nimport { readWindowInputGenerations, writeWindowInputGenerations, type WindowInputGeneration } from "./🪟️window-input-generations/🟦️.ts";');
   const type='export type WindowConfigPackEntry = { readonly window_id: string; readonly window_kind_id: string; readonly envelope_pack: readonly number[] };';
   s=single(s,type,type+'\nexport type CapturedWindowConfigPackEntry = WindowConfigPackEntry & Readonly<{ input_generations: readonly WindowInputGeneration[] }>;');
   s=single(s,'readonly entries: readonly WindowConfigPackEntry[]','readonly entries: readonly CapturedWindowConfigPackEntry[]');
   const start=s.indexOf("export function writeVecWindowConfigPackEntry"), end=s.indexOf("//#endregion",start);
   if(start<0||end<0)throw Error("Window vectors changed");
   return s.slice(0,start)+[
'/** 🖋️ Writes native capture entries with their exact input generations. */',
'export function writeVecCapturedWindowConfigPackEntry(out: number[], entries: readonly CapturedWindowConfigPackEntry[]): void {',
'  writeVarintU64(out, entries.length);',
'  for (const entry of entries) {',
'    writeWindowConfigPackEntry(out, entry);',
'    writeWindowInputGenerations(out, entry.input_generations);',
'  }',
'}',
'/** 🗂️ Reads capture evidence separately from the proof-free restore command. */',
'export function readVecCapturedWindowConfigPackEntry(bytes: Uint8Array, pos: [number]): CapturedWindowConfigPackEntry[] {',
'  const count = readVarintU64(bytes, pos);',
'  return Array.from({ length: count }, () => ({ ...readWindowConfigPackEntry(bytes, pos), input_generations: readWindowInputGenerations(bytes, pos) }));',
'}',''].join('\n')+s.slice(end);
 });
 edit(frame,s=>s.replaceAll("readVecWindowConfigPackEntry","readVecCapturedWindowConfigPackEntry").replaceAll("writeVecWindowConfigPackEntry","writeVecCapturedWindowConfigPackEntry"));
 for(const p of [client,reads,sdk])edit(p,s=>single(s,"AppFrameValue, ChildHeadPackEntry","AppFrameValue, CapturedWindowConfigPackEntry, ChildHeadPackEntry"));
 for(const p of [client,reads])edit(p,s=>single(s,"readWindowConfigs(): Promise<readonly WindowConfigPackEntry[]>","readWindowConfigs(): Promise<readonly CapturedWindowConfigPackEntry[]>"));
 edit(reads,s=>single(s,"      envelope_pack: Array.from(entry.envelope_pack),","      envelope_pack: Array.from(entry.envelope_pack),\n      input_generations: entry.input_generations.map(proof => ({ ...proof })),"));
 edit(handle,s=>single(single(s,"  type WindowConfigPackEntry","  type CapturedWindowConfigPackEntry,\n  type WindowConfigPackEntry"),"readonly readWindowConfigPacks: (instanceId: number) => Promise<readonly WindowConfigPackEntry[]>","readonly readWindowConfigPacks: (instanceId: number) => Promise<readonly CapturedWindowConfigPackEntry[]>"));
 edit(native,s=>single(single(s,"type AppFrameValue, type WindowConfigPackEntry","type AppFrameValue, type CapturedWindowConfigPackEntry, type WindowConfigPackEntry"),"readonly readWindowConfigPacks: (instanceId: number) => Promise<readonly WindowConfigPackEntry[]>","readonly readWindowConfigPacks: (instanceId: number) => Promise<readonly CapturedWindowConfigPackEntry[]>"));
 const candidate=await readFile(ticket+"/draft-window-proof-codec.ts","utf8");
 result.set(proof,single(candidate,"../../../../../../../🧰️framework/🔨️modules/📡️replication","../../📡️replication"));
 const current=await Promise.all(paths.map(p=>readFile(p,"utf8")));
 if(paths.some((p,i)=>before.get(p)!==current[i]))throw Error("Window wire source changed while preparing edits");
 await mkdir(proof.slice(0,proof.lastIndexOf("/")),{recursive:true});
 await writeFile(proof,result.get(proof),{flag:"wx"});
 await Promise.all(paths.map(p=>writeFile(p,result.get(p))));
})("./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END");
