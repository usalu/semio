import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname,join } from "node:path";
import ts from "typescript";
import rows from "./🔣️.json" with {type:"json"};

const source=ts.createSourceFile("compiler.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const compiler=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCompilerStoreOwnedV1");
function imageOpener(node:ts.Node):ts.VariableDeclaration|undefined{
 if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&node.name.text==="withImage")return node;
 return ts.forEachChild(node,imageOpener);
}

test("actual compiler opener proves directory case before calling its writer",async()=>{
 const actual=compiler&&imageOpener(compiler);
 if(!actual)throw Error("Actual compiler image opener required");
 const script=ts.transpileModule("let admittedCaseMode; const "+actual.getText(source)+";",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT ((?1 = 'directory-partition' OR (?1 = 'mounted-image' AND ?4 = 'darwin')) AND ?2 = 'sensitive' AND ?3 = 'none') AS admitted");
  for(const row of rows){
   const platform=row.platform??"darwin";
   const imageControl={},phase={signal:new AbortController().signal},facade={close:async()=>{closed++;}},directory=join(process.cwd(),"virtual-compiler-partition");
   let checked=0,opened=0,closed=0,writes=0,bindings=0;
   const canonical={root:join(directory,"m"),image:join(directory,row.backend==="mounted-image"?"fixed.dmg":"fixed.dir"),recheck:async(control:unknown)=>{expect(control).toBe(phase);if(++checked===2&&row.loss==="recheck")throw Error("lost");}};
   const ports={
    imageControl,host:"original-workspace",dirname,process:{platform},funded:false,adopted:undefined,mounted:undefined,original:undefined,retained:(image:unknown)=>image,compilerCloseEchoesFailureV1:()=>false,refuseCase:()=>Error("case-sensitive target required"),view:(image:unknown)=>image,declaration:Object.freeze({identity:"original-reservation"}),
    DARWIN_RUST_COMPILER_SUBSTRATE_V1:{platform:"darwin",directoryBackend:"directory-partition",mountedBackend:"mounted-image",caseMode:"sensitive"},
    profilePhaseV1:async(_label:string,run:()=>Promise<unknown>)=>run(),
    openRepositoryCachePartitionV1:async(host:string,id:string,control:unknown)=>{expect([host,id,control]).toEqual(["original-workspace","rust",imageControl]);opened++;return facade;},
    withRepositoryPartitionOperationV1:async(image:unknown,control:unknown,run:(canonical:unknown,phase:unknown)=>Promise<unknown>)=>{expect(image).toBe(facade);expect(control).toBe(imageControl);return run(canonical,phase);},
    nativePlatformImageBackendV1:(image:unknown)=>{expect(image).toBe(canonical);return row.backend;},
    nativeDirectoryCaseModeV1:(root:string)=>{expect(root).toBe(directory);expect(checked).toBe(1);if(row.loss==="anchor")throw Error("unreadable anchor");return row.mode;},
    admitDarwinRustCompilerCaseModeV1:(mode:string)=>{if(mode!=="sensitive")throw Error("case-sensitive target required");return mode;},
    nativeImageMountedCaseSensitiveV1:async(root:string,signal:AbortSignal)=>{expect(root).toBe(canonical.root);expect(signal).toBe(phase.signal);expect(checked).toBe(1);return row.mode==="sensitive";},
    requireDarwinRustCompilerSubstrateV1:(host:unknown,image:unknown,control:unknown,mode:unknown,declaration:unknown)=>{expect([host,image,control,mode,declaration]).toEqual(["original-workspace",canonical,phase,"sensitive",ports.declaration]);bindings++;},
    nativeDirectoryProtocolV1:()=>({refusals:{caseInsensitive:"case-sensitive target required"}}),
   };
   const run=Function(...Object.keys(ports),script+"return withImage;")(...Object.values(ports)) as (body:(image:unknown)=>Promise<void>)=>Promise<void>;
   let failure;try{await run(async image=>{expect(image).toBe(facade);writes++;});}catch(error){failure=(error as Error).message;}
   expect(failure,row.id).toBe(row.accepted?undefined:row.loss==="anchor"?"unreadable anchor":row.loss==="recheck"?"lost":"case-sensitive target required");
   expect(oracle.get(row.backend,row.mode,row.loss,platform),row.id).toEqual({admitted:Number(row.accepted)});
   expect([opened,closed,writes],row.id).toEqual([1,1,Number(row.accepted)]);
   expect(bindings,row.id).toBe(Number(row.accepted&&platform==="darwin"));
   expect(checked,row.id).toBe(row.backend!=="unregistered"?(row.loss==="anchor"?1:2):0);
  }
 }finally{db.close();}
});
