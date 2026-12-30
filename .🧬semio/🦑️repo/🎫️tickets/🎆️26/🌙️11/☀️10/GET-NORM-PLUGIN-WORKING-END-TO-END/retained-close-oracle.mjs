import { Database } from "bun:sqlite";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/";
const rows=(await Bun.file(root+"🧪️tests/♻️nested-close.json").json()).cases;
const source=await Bun.file(root+"🧵️retained-command-job/🦀️.rs").text();
const db=new Database(":memory:");
for(const r of rows){const net=r.raw.map((n,i)=>db.query("select ? - ? as n").get(n,r.reserved[i]).n);const useNet=r.reported.every(n=>n===0)&&net.some(n=>n!==0);const expected=useNet?net:r.reported;const status=useNet?"pending":r.status;if(JSON.stringify(expected)!==JSON.stringify(r.expected)||status!==r.expectedStatus)throw Error(r.name);}
if(!source.includes("fn close_work_receipt("))throw Error("production adapter absent");
console.log(JSON.stringify({cases:rows.length,oracle:"sqlite"}));
