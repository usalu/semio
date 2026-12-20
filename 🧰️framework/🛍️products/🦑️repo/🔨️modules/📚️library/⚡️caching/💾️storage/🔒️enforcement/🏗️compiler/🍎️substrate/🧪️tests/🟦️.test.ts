import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};

const source=ts.createSourceFile("substrate.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const body=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireDarwinRustCompilerSubstrateV1");
const protocol=schema.definitions.Protocol.const;

test("Darwin substrate binds case, physical paths and native reservation custody",()=>{
 if(!body)throw Error("Actual Darwin Rust compiler substrate admission required");
 const script=ts.transpileModule(body.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:"),workspace=join(process.cwd(),"virtual"),rust=join(workspace,".cache","b","r"),phase={},layout={root:"m",anchor:"fixed.dir"};
 try{
  const oracle=db.query("SELECT (?1 = ?2 AND ?3 = ?4 AND ?5 = ?6 AND (?7 - ?6) = 1048576 AND (?6 % 1048576) = 0 AND ?8 = 'sensitive' AND ?9 = ?10 AND ?11 = ?12 AND ?10 = ?13) AS admitted");
  for(const row of rows){
   const directory=row.fault==="role"?join(workspace,".cache","b","g"):rust,originalLeases=join(workspace,".cache","b","l","m","data");
   const filesystemBytes=33554432+Number(row.fault==="alignment"),capacityBytes=filesystemBytes+1048576,leaseDirectory=row.fault==="declared-lease"?join(workspace,"foreign"):originalLeases;
   const reservation={directory,filesystemBytes,capacityBytes,leaseDirectory};
   const expectedRoot=join(directory,layout.root),expectedAnchor=join(directory,row.backend==="mounted-image"?"fixed.dmg":layout.anchor),caseMode=row.fault==="case"?"fold-safe":"sensitive";
   const image={root:row.fault==="root"?join(directory,"other"):expectedRoot,image:row.fault==="anchor"?join(workspace,"fixed.dir"):expectedAnchor,
    filesystemBytes:filesystemBytes-(row.fault==="geometry"?1048576:0),maximumPhysicalBytes:capacityBytes};
   const actualLease=row.fault==="lease"?join(workspace,"wrong"):leaseDirectory;
   let reached=0;
   const ports={join,protocol,schema,validateJsonSchemaSubset,DARWIN_RUST_COMPILER_PARTITION_V1:"rust",nativePlatformImageBackendV1:()=>row.backend??"directory-partition",nativeImageRootV1:(path:string)=>join(path,"m"),nativeStorageBackingFilenameV1:(backend:string)=>backend==="mounted-image"?"fixed.dmg":"fixed.dir",nativeDirectoryProtocolV1:()=>layout,
    repositoryPartitionBaseDirectoryV1:(root:unknown,partition:unknown)=>{expect([root,partition]).toEqual([workspace,"rust"]);return rust;},
    repositoryLeaseDirectoryV1:(root:unknown)=>{expect(root).toBe(workspace);return originalLeases;},
    requireNativePlatformImageBindingV1:(issued:unknown,control:unknown,binding:{leaseDirectory:string})=>{
     expect(issued).toBe(image);expect(control).toBe(phase);expect(binding).toEqual({directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes:capacityBytes});
     reached++;if(binding.leaseDirectory!==actualLease)throw Error("Exact Native partition receipt required");
    }};
   const run=Function(...Object.keys(ports),script+"return requireDarwinRustCompilerSubstrateV1;")(...Object.values(ports)) as (...args:unknown[])=>void;
   let accepted=true;try{run(workspace,image,phase,caseMode,reservation);}catch{accepted=false;}
   expect(accepted,row.id).toBe(row.accepted);
   expect(reached,row.id).toBe(Number(row.fault==="none"||row.fault==="lease"));
   expect(oracle.get(image.root,expectedRoot,image.image,expectedAnchor,image.filesystemBytes,filesystemBytes,capacityBytes,caseMode,actualLease,leaseDirectory,directory,rust,originalLeases),row.id).toEqual({admitted:Number(row.accepted)});
  }
 }finally{db.close();}
});
