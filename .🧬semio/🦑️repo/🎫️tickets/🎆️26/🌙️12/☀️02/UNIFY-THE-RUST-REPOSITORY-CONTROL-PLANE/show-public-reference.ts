import {strict as assert} from "node:assert";
import {readFile} from "node:fs/promises";
import {isAbsolute,relative} from "node:path";

const corpus=JSON.parse(await readFile(new URL("./show-public-cases.json",import.meta.url),"utf8"));
type Result={exitCode:number|null;stdout:Buffer|Uint8Array;stderr:Buffer|Uint8Array};
type Query=(args:readonly string[],language:"en"|"de",mode:"native"|"retained")=>Result|Promise<Result>;

/** 🔎️ Checks an already seeded owned public graph through both query implementations. */
export async function assertPublicShowCorpusV1(query:Query,root:string):Promise<number>{
 let count=0;
 for(const row of corpus.cases)for(const language of ["en","de"] as const){
  const expected=corpus[row.result],json=JSON.stringify(expected,null,2)+"\n";
  for(const mode of ["retained","native"] as const){
   const actual=await query(row.args.map((arg:string)=>arg==="$LANG"?language:arg),language,mode),out=Buffer.from(actual.stdout).toString(),err=Buffer.from(actual.stderr).toString();
   assert.equal(actual.exitCode,0,`${row.id}/${language}/${mode}: ${err}`);
   assert.equal(err.includes("fixture unavailable"),row.result!=="project",`${row.id}/${language}/${mode}: withheld diagnostic scope`);
   if(row.format==="file"){
    const path=out.trim(),distance=relative(root,path);
    assert.ok(isAbsolute(path)&&distance!==""&&!distance.startsWith("..")&&!isAbsolute(distance),`${row.id}: report escaped private root`);
    assert.equal(await readFile(path,"utf8"),json,`${row.id}/${language}/${mode}`);
   }else assert.equal(out,row.format==="text"?expected.join("\n")+"\n":json,`${row.id}/${language}/${mode}`);
   count++;
  }
 }
 return count;
}

if(import.meta.main){
 const [gate,root,source,checkout]=process.argv.slice(2);
 if(!gate||!root||!source||!checkout)throw Error("Expected seeded fixture gate, private root, retained source and execution checkout");
 const count=await assertPublicShowCorpusV1((args,language,mode)=>Bun.spawnSync([gate,"--repo",root,...args],{cwd:root,env:{...process.env,SEMIO_PROOF_CURRENT_CATALOGUE:mode,SEMIO_PROOF_SOURCE:source,SEMIO_PROOF_EXECUTION_CHECKOUT:checkout,SEMIO_PRIVATE_REPOSITORY:root,SEMIO_LANGUAGE:language},stdout:"pipe",stderr:"pipe",timeout:46000}),root);
 process.stdout.write(JSON.stringify({version:1,checks:count})+"\n");
}
