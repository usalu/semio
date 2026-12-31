const fs=require("node:fs"),path=require("node:path"),_=require("lodash");
const p=path.resolve(__dirname,"../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🗃️published/🧪️tests/🔣️.csv");
const rows=fs.readFileSync(p,"utf8").trim().split("\n").slice(1),slots={};
for(const row of rows){const [owner,s,i,want]=row.split(","),slot=Number(s),index=Number(i),key="owner"+owner+"slot"+s;const have=_.has(slots,key);const accept=slot<16&&(!have||_.get(slots,key)===index);if(accept!==(want==="true"))throw Error(row);if(accept)_.set(slots,key,index)}
console.log(rows.length+" slot cases agree with lodash");
