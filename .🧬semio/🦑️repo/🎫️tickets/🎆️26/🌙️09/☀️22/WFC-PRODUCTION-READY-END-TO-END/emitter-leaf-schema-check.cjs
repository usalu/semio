const fs = require("node:fs"), path = require("node:path"), Ajv = require("ajv");
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname,name),"utf8"));
const validate = new Ajv({allErrors:true}).compile(read("emitter-leaf-ownership.schema.json"));
const fixture=read("emitter-leaf-ownership.json");
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
if (validate({...fixture,forbiddenNormalOwner:"other"})) throw Error("bad forbidden owner was accepted");
console.log("leaf ownership contract validates and rejects altered authority");
