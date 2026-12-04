import {readFileSync,readdirSync,lstatSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";

const worker=process.argv.at(-1),workspace=process.cwd(),store=join(workspace,".cache/b/d/m"),directory=join(store,"generation");
const receipt=readdirSync(directory).filter(name=>name.endsWith(".receipt.json")).map(name=>JSON.parse(readFileSync(join(directory,name),"utf8"))).find(row=>row.scope===".");
if(!worker||!receipt)throw Error("Exact optimized worker and local sealed root receipt required");
const evidence=receipt.membership.frontier,texts=new Set<string>(receipt.membership.texts.map((row:{path:string})=>row.path));
const body=JSON.stringify({version:1,workspace,store,evidence,manifestTexts:[...texts]});

function reference(){
 const bytes=readFileSync(join(directory,evidence.name));
 if(bytes.length!==evidence.bytes||createHash("sha256").update(bytes).digest("hex")!==evidence.sha256)throw Error("Immutable frontier moved");
 const parsed=bytes.toString("utf8").slice(0,-1).split("\n").map(row=>JSON.parse(row));
 if(parsed.length!==evidence.rows)throw Error("Complete frontier required");
 const rows=[],directories=new Map<string,number>(),changed=new Set<string>();
 for(const row of parsed){
  const [type,path]=row;
  let facts;
  try{facts=lstatSync(join(workspace,path),{bigint:true,throwIfNoEntry:false});}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOTDIR")throw error;}
  if(type==="s"){
   if(texts.has(path)&&facts?.isFile())continue;
   const kind=facts?.isSymbolicLink()?"symlink":facts?.isDirectory()?"directory":facts?.isFile()?"file":"other";
   const now=facts?[kind,String(facts.dev),String(facts.ino),Number(facts.mode)]:["missing"];
   if(JSON.stringify(now)!==JSON.stringify(row.slice(2)))rows.push(row);
   continue;
  }
  directories.set(path,row[10]);
  if(facts?.isDirectory()){
   if(row[7]===1&&String(facts.dev)===row[2]&&String(facts.ino)===row[3]&&Number(facts.mode)===row[4]&&String(facts.mtimeNs)===row[5]&&String(facts.ctimeNs)===row[6])continue;
  }else if(row[10]===0&&!facts?.isSymbolicLink())continue;
  rows.push(row);
  changed.add(path);
 }
 return {version:1,sha256:evidence.sha256,rows,flags:[...directories].filter(([path])=>path!=="."&&changed.has(dirname(path)))};
}

function native(){
 const result=Bun.spawnSync([worker!,"--verify-repo-dependency-frontier-v1"],{stdin:Buffer.from(body)});
 if(result.exitCode!==0)throw Error("Native frontier refused: "+result.exitCode);
 return JSON.parse(result.stdout.toString());
}

const samples={reference:[] as number[],native:[] as number[]};
for(let trial=0;trial<8;trial++){
 const order=trial%2?["native","reference"]as const:["reference","native"]as const,answers=[];
 for(const mode of order){
  const started=performance.now();
  answers.push((mode==="native"?native:reference)());
  if(trial)samples[mode].push(performance.now()-started);
 }
 if(JSON.stringify(answers[0])!==JSON.stringify(answers[1]))throw Error("Physical frontier changed or differed between the paired reads");
}
console.log(JSON.stringify({rows:evidence.rows,bytes:evidence.bytes,...samples}));
