/** 🎯️ Names every main entry of a plan whose own status is not accepted, and counts all blockers per status; reads only. Usage: blockers-heads.ts <root> <plan.json> */
import {readFileSync} from "node:fs";
import {Blockers} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🗄️store/🟦️.ts";
const [root,file]=process.argv.slice(2),rows=new Blockers(root!,"g1-server").list({} as never,Date.now()).blockers,status=new Map(rows.map(row=>[row.id,row.status]));
const mains=[...new Set((JSON.parse(readFileSync(file!,"utf8")) as {main?:string}[]).flatMap(row=>row.main===undefined?[]:[row.main]))];
console.log(mains.map(id=>`${id} ${status.get(id)}`).join("\n"));console.log(rows.filter(row=>row.status==="open").map(row=>row.id).join(" "));
