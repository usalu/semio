const path=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts";
const {capacityUnitFloorV1}=await import(path);
const rows=JSON.parse(await Bun.stdin.text());
console.log(JSON.stringify(rows.map((row:{flags:string[]})=>{try{return {floor:capacityUnitFloorV1(row.flags)??null}}catch(e){return {error:String(e)}}})));
