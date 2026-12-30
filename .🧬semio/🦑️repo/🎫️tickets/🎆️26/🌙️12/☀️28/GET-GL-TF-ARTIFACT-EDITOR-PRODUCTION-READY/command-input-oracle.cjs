const fs=require("node:fs"),{toByteArray}=require("base64-js");
const f=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
for(const c of f.cases){const n=c.payload.startsWith("data:")?Buffer.from(toByteArray(c.payload.split(";base64,",2)[1])):Buffer.from(c.payload,"utf8");if(!n.equals(Buffer.from(c.bytes)))throw Error(c.name)}
console.log(`base64-js and UTF-8 input oracle: ${f.cases.length} cases passed`);
