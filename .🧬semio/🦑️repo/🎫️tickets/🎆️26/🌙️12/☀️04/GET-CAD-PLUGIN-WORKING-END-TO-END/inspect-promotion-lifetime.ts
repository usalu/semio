import{readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed");
for(const file of ["../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs","../🧷️format-stamps/🔄️reexec/🟨️.mjs","🔁️promoter/🎟️capacity/🟦️.ts"]){const lines=readFileSync(join(root,file),"utf8").split("\n");console.log("\n"+file+"\n"+lines.flatMap((s,i)=>/export |requestReplacementV1|superviseWorkersV1|spawn\(|\.ended\(|retainReservation|grant/.test(s)?[`${i+1}: ${s.slice(0,700)}`]:[]).join("\n"));}
