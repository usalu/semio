import Ajv from "ajv";
import schema from "./folder-witness.schema.json" with {type:"json"};
import cases from "./folder-witness.json" with {type:"json"};
const ajv=new Ajv({strict:false});if(!ajv.validate(schema,cases))throw Error(JSON.stringify(ajv.errors));
for(const row of cases){
 const allowed=row.cancel!=="before"&&row.writerSession===row.observedSession&&row.writerDocument===row.observedDocument&&row.writerIncarnation===row.observedIncarnation&&row.writerGeneration===row.observedGeneration&&(row.acceptedRead?row.candidate:row.observed)===row.actual;
 const result=!allowed?"rejected":row.cancel==="after"?"committed-unacknowledged":"committed";
 if(result!==row.result)throw Error(row.name+": "+result+" != "+row.result);
}
console.log("Schema and scalar model: "+cases.length+" proposed witness cases pass");
