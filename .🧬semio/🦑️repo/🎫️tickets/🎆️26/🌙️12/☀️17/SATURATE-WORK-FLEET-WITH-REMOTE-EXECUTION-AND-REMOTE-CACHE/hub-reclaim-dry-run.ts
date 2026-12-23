/** 🔭️ Lists what the first nightly compaction of the hub would delete, on the present store, without writing or removing anything: it runs the staged `compactV1` in plan mode. Usage: bun hub-reclaim-dry-run.ts <stage tree> <report file> */
import {statSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const [tree,report]=process.argv.slice(2),store="/Users/Shared/semio-store";
if(tree===undefined||report===undefined)throw Error("Usage: bun hub-reclaim-dry-run.ts <stage tree> <report file>");
const operations=join(resolve(tree),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts");
const {compactV1}=await import(operations);
const rows:{file:string;bytes:number;mtimeMs:number}[]=[];
const result=await compactV1(store,"g1-server",14,undefined,()=>{},Date.now,{collectBlobs:true,plan:true,doomed:(file:string,bytes:number)=>{rows.push({file,bytes,mtimeMs:statSync(file).mtimeMs});}});
const kind=(file:string):string=>file.includes("/v1/snapshots/")?"snapshot":file.includes("/v1/blobs/")?"blob":file.includes("/segments/")?"journal segment":"other";
const groups=new Map<string,{files:number;bytes:number}>();
for(const row of rows){const group=groups.get(kind(row.file))??{files:0,bytes:0};group.files++;group.bytes+=row.bytes;groups.set(kind(row.file),group);}
const date=(ms:number):string=>new Date(ms).toISOString().slice(0,16).replace("T"," "),gigabytes=(bytes:number):string=>(bytes/1e9).toFixed(2);
const lines=[`# Dry run of the first nightly compaction on the hub, ${date(Date.now())} UTC`,"",`Nothing was written or removed. Result: ${JSON.stringify(result)}`,"","| kind | files | GB |","|---|---|---|",...[...groups].map(([name,group])=>`| ${name} | ${group.files} | ${gigabytes(group.bytes)} |`),"","## Every file it would delete (blobs: path is the SHA-256 of the content)","",...rows.sort((left,right)=>left.file<right.file?-1:1).map(row=>`${date(row.mtimeMs)} ${row.bytes} ${row.file.slice(store.length+1)}`)];
writeFileSync(report,lines.join("\n")+"\n");
console.log(lines.slice(0,8+groups.size).join("\n"));
