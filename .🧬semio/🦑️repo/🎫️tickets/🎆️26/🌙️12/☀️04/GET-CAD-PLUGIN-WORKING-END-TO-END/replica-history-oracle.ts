import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/history-scan.json";
const rows=JSON.parse(readFileSync(file,"utf8"));const db=new Database(":memory:");
for(const row of rows){let actual:string[]=[];try{const bytes=new TextEncoder().encode(row.text),data=row.invalidTail?Uint8Array.from([...bytes,255]):bytes,text=new TextDecoder("utf-8",{fatal:true}).decode(data);const parsed=text.split("\n").flatMap(line=>{try{const v=JSON.parse(line).value;return typeof v==="string"?[v]:[]}catch{return[]}});actual=(db.query("select distinct value from json_each(?1) order by value").all(JSON.stringify(parsed)) as {value:string}[]).map(x=>x.value);}catch{}if(JSON.stringify(actual)!==JSON.stringify([...row.expected].sort()))throw Error(row.name);}
db.close();console.log("Independent UTF-8 and SQLite vectors passed");
