import Ajv from "ajv";
import schema from "./folder-noop.schema.json" with { type: "json" };
import rows from "./folder-noop.json" with { type: "json" };
const validate=new Ajv().compile(schema);if(!validate(rows))throw Error(JSON.stringify(validate.errors));
for(const x of rows){const result=x.held!==x.current||x.issuer!==x.writer?"rejected":x.stored===x.candidate?"unchanged":"committed";if(result!==x.outcome)throw Error(x.name+": "+result)}
console.log("Schema and independent scalar vectors pass");
