/** 🏭️ Generates, or checks, the codec module of one persisted record declaration: `bun 🏭️generate/🟦️.ts <schema.json> <Definition> <codec.ts> [--check]` (through `repo tools exec --light bun -- …`). With `--check` it writes nothing and exits 1 when the codec on disk differs from what the declaration generates.
 * @see ../🟦️.ts */
import {readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {generatePersistedRecordCodecV1,persistedRecordErrorV1,type PersistedRecordSchemaV1} from "../🟦️.ts";

const runtimeFile=fileURLToPath(new URL("../🟦️.ts",import.meta.url)),selfFile=fileURLToPath(import.meta.url);
const specifierV1=(from:string,to:string)=>{const path=relative(dirname(from),to).split(sep).join("/");return path.startsWith(".")?path:`./${path}`;};

/** 🧾️ The text the declaration `definition` of `schema` generates for the codec file `codecFile` when the schema lives in `schemaFile`, and the command that regenerates it. */
export function persistedRecordCodecTextV1(schema:PersistedRecordSchemaV1,definition:string,schemaFile:string,codecFile:string):Readonly<{expected:string;command:string}>{
 const root=resolve(dirname(selfFile),"../../../../.."),path=(file:string)=>relative(root,file).split(sep).join("/");
 const command=`repo tools exec --light bun -- ${path(selfFile)} ${path(schemaFile)} ${definition} ${path(codecFile)}`;
 return Object.freeze({expected:generatePersistedRecordCodecV1(schema,definition,{runtime:specifierV1(codecFile,runtimeFile),schema:specifierV1(codecFile,schemaFile),command}),command});
}

/** 🧾️ The text the declaration `definition` of the schema file `schemaFile` generates for the codec file `codecFile`, and the text on disk (`undefined` when there is none). */
export function persistedRecordCodecV1(schemaFile:string,definition:string,codecFile:string):Readonly<{expected:string;actual:string|undefined;command:string}>{
 const {expected,command}=persistedRecordCodecTextV1(JSON.parse(readFileSync(schemaFile,"utf8")) as PersistedRecordSchemaV1,definition,schemaFile,codecFile);
 let actual:string|undefined;try{actual=readFileSync(codecFile,"utf8");}catch{actual=undefined;}
 return Object.freeze({expected,actual,command});
}

/** 🚦️ Throws the bilingual `stale` error when the codec on disk is not what its declaration generates. */
export function requireFreshPersistedRecordCodecV1(schemaFile:string,definition:string,codecFile:string):void{
 const codec=persistedRecordCodecV1(schemaFile,definition,codecFile);
 if(codec.actual!==codec.expected)throw persistedRecordErrorV1("stale",{path:codecFile,definition,command:codec.command});
}

if(import.meta.main){
 const words=process.argv.slice(2),check=words.includes("--check"),[schemaFile,definition,codecFile]=words.filter(word=>word!=="--check");
 if(schemaFile===undefined||definition===undefined||codecFile===undefined){process.stderr.write("usage: <schema.json> <Definition> <codec.ts> [--check]\nVerwendung: <schema.json> <Definition> <codec.ts> [--check]\n");process.exit(2);}
 const schemaPath=resolve(schemaFile),codecPath=resolve(codecFile);
 try{
  if(check)requireFreshPersistedRecordCodecV1(schemaPath,definition,codecPath);
  else{const {expected}=persistedRecordCodecV1(schemaPath,definition,codecPath),temporary=`${codecPath}.${process.pid}.tmp`;writeFileSync(temporary,expected);renameSync(temporary,codecPath);}
 }catch(error){process.stderr.write(`${(error as Error).message}\n`);process.exit(1);}
}
