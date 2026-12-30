const Ajv=require("ajv");
const cases=require("./stale-compare.cases.json"),schema=require("./stale-compare.schema.json");
if(!new Ajv({strict:false}).compile(schema)(cases))throw Error("invalid cases");
console.log(JSON.stringify({cases:cases.length,valid:true}));
