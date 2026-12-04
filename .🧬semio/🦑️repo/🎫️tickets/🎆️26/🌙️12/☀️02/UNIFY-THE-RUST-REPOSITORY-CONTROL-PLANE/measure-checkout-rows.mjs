import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const [owner,cut,candidate]=process.argv.slice(2);
const encoders=await Promise.all((candidate?[owner,candidate]:[owner]).map(async source=>({
 api:await import(pathToFileURL(source).href),formatMs:[],
})));
const image=await readFile(join(cut,".snapshot.rows"),"utf8");
const {digest}=JSON.parse(await readFile(join(cut,".snapshot.json"),"utf8"));
const paths=image.trimEnd().split("\n").map(line=>{
 const [kind,path,value,mode]=line.split("\t");
 return kind==="f"?{kind:"file",path,sha256:value,executable:mode==="x",bytes:0}:{kind:"link",path,target:value};
});
const expected=paths.length;
const rows=paths.filter(row=>row.kind==="file").sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0).concat(paths.filter(row=>row.kind==="link"));
if(rows.length!==expected)throw Error("Lost rows");
for(let i=0;i<5;i++){
 for(const {api,formatMs} of i%2===0?encoders:encoders.toReversed()){
  global.gc?.();
  const start=performance.now();
  const actual=api.checkoutRowsTextV1(rows);
  const elapsedMs=performance.now()-start;
  if(actual!==image||createHash("sha256").update(actual).digest("hex")!==digest)throw Error("Different physical source rows");
  formatMs.push(Math.round(elapsedMs*10)/10);
 }
}
const results=encoders.map(({formatMs})=>({digest,entries:expected,formatMs}));
console.log(JSON.stringify(candidate?{before:results[0],after:results[1]}:results[0]));
