import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import { SupersedeGateV1 } from "./🗑️generated/supersede-candidate.ts";

const source=readFileSync(join(import.meta.dir,"🗑️generated/open-caller-candidate.tsx"),"utf8");
const ast=ts.createSourceFile("scope.tsx",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);let found:ts.VariableDeclaration[]=[];
function visit(node:ts.Node){if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&node.name.text==="openKeptFile")found.push(node);ts.forEachChild(node,visit);}visit(ast);
if(found.length!==1||!found[0]!.initializer||!ts.isArrowFunction(found[0]!.initializer))throw Error("openKeptFile declaration changed");
const code=ts.transpileModule(`return (${found[0]!.initializer.getText(ast)});`,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
const factory=new Function("folderStoreRefusedV1","documentLibraryModeV1","core","supersedeGateV1","beginDocumentTransferV1","transferInFlightRef",code);
const tick=async()=>{for(let i=0;i<30;i++)await Promise.resolve();};

test("canceled kept-file open settles during an outstanding gate read",async()=>{
 let release!:()=>void,started!:()=>void;const held=new Promise<void>(r=>{release=r;}),entered=new Promise<void>(r=>{started=r;});
 const gate=new SupersedeGateV1(),abort=new AbortController();let result:boolean|undefined,begun=0;
 gate.connect({capture:async()=>{started();await held;return null;}});
 const open=factory(()=>false,()=>false,{localDataDir:"/@browser",sessionRef:{}},()=>gate,()=>{begun++;return false;},{});
 const first=open({name:"Plan"},abort.signal).then((value:boolean)=>{result=value;});await entered;abort.abort();await tick();const seen=result;release();await first;
 expect(seen).toBe(false);expect(begun).toBe(0);
});

test("aborting as gate permits still refuses before transfer begins",async()=>{
 const abort=new AbortController();let begun=0,passed:AbortSignal|undefined;
 const open=factory(()=>false,()=>false,{localDataDir:"/@browser",sessionRef:{}},()=>({allow:async(signal:AbortSignal)=>{passed=signal;abort.abort();return true;}}),()=>{begun++;return false;},{});
 expect(await open({name:"Plan"},abort.signal)).toBe(false);expect(passed).toBe(abort.signal);expect(begun).toBe(0);
});
