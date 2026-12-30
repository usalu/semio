const fs=require('node:fs'),path=require('node:path'),Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'native-policy-attestation.schema.json'),'utf8')),fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'native-policy-owner-wire.cases.json'),'utf8'));
const check=new Ajv().compile({$ref:'#/definitions/OwnerEvidence',definitions:schema.definitions});for(const row of fixture.cases)if(check(row.value)!==row.valid)throw Error(row.name);console.log(JSON.stringify({model:'node-ajv',ownerWireCases:fixture.cases.length,allMatched:true}));
