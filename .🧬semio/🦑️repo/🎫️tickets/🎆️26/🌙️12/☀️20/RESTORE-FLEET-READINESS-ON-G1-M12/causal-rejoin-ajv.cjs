const fs = require('fs');
const Ajv = require('ajv');
const directory = __dirname;
const schema = JSON.parse(fs.readFileSync(`${directory}/causal-rejoin.schema.json`, 'utf8'));
const fixture = JSON.parse(fs.readFileSync(`${directory}/causal-rejoin.cases.json`, 'utf8'));
const validate = new Ajv({allErrors:true}).compile(schema);
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
console.log(`AJV validated ${fixture.cases.length} causal admission fixture cases`);
