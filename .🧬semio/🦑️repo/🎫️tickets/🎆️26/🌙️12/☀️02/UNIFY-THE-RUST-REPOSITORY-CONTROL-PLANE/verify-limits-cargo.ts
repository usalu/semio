import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";

const root=resolve(process.argv[2]??"."),nativePath=process.argv[3],modules=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const {runLimitsCliV1}=await import(pathToFileURL(resolve(modules,"📚️library/🏗️build/🚧️limits/⌨️command/🟦️.ts")).href);
const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_FLEET_STORE_ROOT:""};
const started=performance.now(),lines:string[]=[];
const code=await runLimitsCliV1(root,process.argv.length>4?process.argv.slice(4):["--all","--json"],environment,(line:string)=>lines.push(line),{
 directory:root,notice:(line:string)=>console.error(line),check:{store:undefined}
});
const oracle=JSON.parse(lines.join("\n"));
console.error(JSON.stringify({code,elapsedMs:performance.now()-started}));
console.log(JSON.stringify(oracle));
if(nativePath){
 const native=JSON.parse(readFileSync(nativePath,"utf8"));
 for(const key of ["files","manifests","aggregates","crates","peaks","page","pages"]){
  if(native[key]!==oracle[key])console.error(JSON.stringify({key,native:native[key],oracle:oracle[key]}));
 }
 const comparable=(row:Record<string,unknown>)=>[row.kind,row.code,row.subject,row.line,row.value,row.limit,row.status].join("|");
 const left=new Set(native.rows.map(comparable)),right=new Set(oracle.rows.map(comparable));
 console.error(JSON.stringify({nativeOnly:[...left].filter(key=>!right.has(key)),oracleOnly:[...right].filter(key=>!left.has(key))}));
}
