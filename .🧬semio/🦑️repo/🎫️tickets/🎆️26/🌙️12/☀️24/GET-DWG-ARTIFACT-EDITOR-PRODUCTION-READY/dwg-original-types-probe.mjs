import ts from "typescript";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const helper=await Bun.file(base+"/🏛️ShellHost/📤️document-transfer-tabs/📥️original-natural-file/🟦️.ts").text();
const scope=await Bun.file(base+"/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx").text();
const wire=await Bun.file("🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts").text();
const id=wire.match(/export type AppDocumentIdentity = [^\n]+/)[0].replace("export ","");
const content=helper.replace(/^import .*?;\n/m,'declare function readPickedFileRangeV1(blob: Pick<Blob,"slice">, start: number, end: number, signal: AbortSignal): Promise<Uint8Array>;\n')+"\n"+id+"\n"+[
'type NaturalSourceFileV1=Pick<Blob,"size" | "slice">;',
'declare const signal: AbortSignal, blob: Blob, helperOwner: object, bytes: Uint8Array;',
'declare const progress: (completed:number,total:number|null)=>void;',
'declare function natural(source: NaturalSourceFileV1): void;',
'declare function identities(): Promise<AppDocumentIdentity>;',
'async function check() {',
' const staged:Blob=await stageOriginalNaturalFileV1(blob,signal,progress);',
' natural(staged);',
' const matched:boolean=await originalNaturalPrefixMatchesV1(staged,"AC1024",signal);',
' holdOriginalNaturalFileV1(helperOwner,"s.stdio.dwg@ac1024",staged,bytes);',
' const selected:Blob|null=await findOriginalNaturalFileV1(helperOwner,"s.stdio.dwg@ac1024",bytes,signal,progress);',
' const before=await identities(), after=await identities();',
' const valid:boolean=sameOriginalNaturalRevisionV1(7,before,after,before);',
' forgetOriginalNaturalFileV1(helperOwner);',
' if (before.parent_document_id !== null && before.parent_document_id===after.parent_document_id && before.base_revision===after.base_revision) return selected;',
' return null;',
'}'].join("\n");
const begin=scope.indexOf("        const publish = async (heldOwner: () => boolean) => {");
const end=scope.indexOf("        const beforeOriginal =",begin);
if(begin<0||end<0)throw Error("held publish boundary");
const publish=scope.slice(begin,end);
const file="/virtual/dwg-contract.ts",options={strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,lib:["lib.es2022.d.ts","lib.dom.d.ts"]};
const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host),read=host.readFile.bind(host),exists=host.fileExists.bind(host);
host.getSourceFile=(name,lang,...rest)=>name===file?ts.createSourceFile(name,content,lang,true):get(name,lang,...rest);
host.readFile=name=>name===file?content:read(name);host.fileExists=name=>name===file||exists(name);
const complete=content+"\n"+"type DocumentArchivePack={parent_pack:number[]};\ntype OpenDocumentSession={plugin:object;session:{instanceId:number;app:{id:string}};documentId:string};\ndeclare const originalCandidate:{source:Blob;formatKind:string}|undefined;\ndeclare const archive:DocumentArchivePack|undefined;\ndeclare const beforeOriginal:AppDocumentIdentity|undefined,afterOriginal:AppDocumentIdentity|undefined;\ndeclare const owner:{handle:{readAppDocumentIdentity:(id:number)=>Promise<AppDocumentIdentity>};app:{id:string}};\ndeclare const instanceId:number, program:{label:string;breadcrumb:string[]}|undefined;\ndeclare const core:{openDocumentSessionsRef:{current:Map<string,OpenDocumentSession>}};\ndeclare const task:{signal:AbortSignal};\ndeclare function encodeDocumentArchiveBytes(a:DocumentArchivePack):Uint8Array;\ndeclare function publishOpenedProgram(a:unknown,b:unknown,c:()=>boolean):Promise<boolean>;"+"\n"+publish;
host.getSourceFile=(name,lang,...rest)=>name===file?ts.createSourceFile(name,complete,lang,true):get(name,lang,...rest);
host.readFile=name=>name===file?complete:read(name);
const program=ts.createProgram([file],options,host), errors=ts.getPreEmitDiagnostics(program);
if(errors.length){console.log(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:()=>process.cwd(),getCanonicalFileName:x=>x,getNewLine:()=>"\n"}));process.exit(1)}
console.log("TypeScript 5.9 strict: landed helper source, real identity type, Blob/paged and progress/nullable contract passed; isolated shell stub and landed publication callback only");
