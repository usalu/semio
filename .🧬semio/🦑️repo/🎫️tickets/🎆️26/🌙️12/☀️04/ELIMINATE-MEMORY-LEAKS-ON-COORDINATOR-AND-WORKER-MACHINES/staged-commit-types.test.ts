import {test,expect} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";

test("authored staged commit types widen identity and preserve payload",()=>{
 const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts", source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 const names=new Set(["SealedResolutionV1","SealedStagedV1","SealedCommittedV1"]),declarations=source.statements.filter(node=>(ts.isInterfaceDeclaration(node)||ts.isTypeAliasDeclaration(node))&&names.has(node.name.text));
 expect(declarations).toHaveLength(3);const fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="commitStagedSealedV1");if(!fn||!ts.isFunctionDeclaration(fn)||!fn.type)throw Error("commit signature missing");
 const text=[
 'type SealedStatusV1="staged"|"promoted"|"moved";',
 'interface SealedPointerV1 {readonly digest:string}',
 'interface SealedRowV1 {readonly path:string}',
 'type SealedMovedRefusalV1="peer";',
 'interface SealedReceiptV1 {readonly changes?:string}',
 ...declarations.map(node=>node.getText(source)),
 'declare function commitStagedSealedV1<T extends SealedStagedV1>(staged:T):'+fn.type.getText(source)+';',
 'type Assert<T extends true>=T;',
 'type IsEqual<A,B>=(<T>()=>T extends A?1:2) extends (<T>()=>T extends B?1:2)?true:false;',
 'declare const literal:SealedResolutionV1 & {readonly status:"staged";readonly pointer:SealedPointerV1 & {readonly digest:"fixture"}};',
 'const committed=commitStagedSealedV1(literal);',
 'type Status=Assert<IsEqual<Awaited<typeof committed>["status"],SealedStatusV1>>;',
 'type Digest=Assert<IsEqual<Awaited<typeof committed>["pointer"]["digest"],string>>;',
 'type Payload=Assert<IsEqual<Awaited<typeof committed>["text"],string>>;',
 'declare const metadata:SealedStagedV1;',
 'const metadataResult=commitStagedSealedV1(metadata);',
 '// @ts-expect-error metadata has no serialized payload',
 'type NoPayload=Awaited<typeof metadataResult>["text"];',
 '// @ts-expect-error returned status can change',
 'const wrong:Promise<{status:"staged"}>=committed;',
 ].join("\n");
 const name="/virtual/staged-types.ts", options:ts.CompilerOptions={strict:true,noEmit:true,target:ts.ScriptTarget.ES2022,skipLibCheck:true},host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host),get=host.getSourceFile.bind(host);
 host.readFile=file=>file===name?text:read(file);host.fileExists=file=>file===name||exists(file);host.getSourceFile=(file,language,onError,create)=>file===name?ts.createSourceFile(file,text,language,true):get(file,language,onError,create);
 const program=ts.createProgram([name],options,host),diagnostics=ts.getPreEmitDiagnostics(program);expect(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCurrentDirectory:()=>"/",getCanonicalFileName:x=>x,getNewLine:()=>"\n"})).toBe("");
});
