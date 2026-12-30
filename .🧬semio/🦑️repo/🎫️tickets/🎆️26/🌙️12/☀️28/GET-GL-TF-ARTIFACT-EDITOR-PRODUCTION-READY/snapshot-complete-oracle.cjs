const fs = require("fs");
const Ajv = require("ajv");
const input = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const schema = {type:"object",required:["cases"],properties:{cases:{type:"array",items:{type:"object",required:["name","required","buffers","rows","result"],properties:{name:{type:"string"},required:{type:"array",items:{type:"string"}},buffers:{type:"array",items:{type:"object",required:["length","uri","pairs"],properties:{length:{type:"integer",minimum:0},uri:{type:["string","null"]},pairs:{type:["array","null"]}}}},rows:{type:"array",items:{type:"integer",minimum:0}},result:{enum:["ready","external","binary"]},ordinal:{type:"integer",minimum:0}}}}}};
const valid = new Ajv().compile(schema); if (!valid(input)) throw Error(JSON.stringify(valid.errors));
const ext = "EXT_meshopt_compression";
for (const c of input.cases) {
 let result = "ready", ordinal;
 for (const [i, b] of c.buffers.entries()) {
  if (i < c.rows.length && c.rows[i] >= b.length) continue;
  const placeholder = i < c.rows.length && c.rows[i] === 0 && b.uri === null && c.required.includes(ext) && Array.isArray(b.pairs) && b.pairs.some(([k,v]) => k === ext && Array.isArray(v) && v.some(([key,val]) => key === "fallback" && val === true));
  if (!placeholder) { result = b.uri === null ? "binary" : "external"; ordinal = i; break; }
 }
 if (result !== c.result || ordinal !== c.ordinal) throw Error(`${c.name}: ${result}/${ordinal} != ${c.result}/${c.ordinal}`);
}
console.log(`AJV schema and independent JavaScript oracle: ${input.cases.length} cases passed`);
