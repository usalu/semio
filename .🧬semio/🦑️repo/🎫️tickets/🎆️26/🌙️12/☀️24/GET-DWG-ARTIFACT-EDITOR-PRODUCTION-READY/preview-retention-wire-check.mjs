import assert from "node:assert/strict";
import Ajv from "ajv";
import protobuf from "protobufjs";
import { buildSchema, graphqlSync, GraphQLObjectType, GraphQLSchema } from "graphql";
import { changes } from "./preview-retention-next.mjs";
const schema = JSON.parse([...changes].find(([name])=>name.endsWith("/🧬️schema/🔣️.json"))[1]);
const check=new Ajv({strict:false}).compile({$ref:"#/definitions/tableRecordBody",definitions:schema.definitions});
const common={name:"Model",xrefResolution:0};
const preview={sourceVersion:"AC1018",bytes:[0,1,128,255]};
for(const blockPreview of [undefined,null,{...preview,bytes:[]},preview]) {
  const value={common,...blockPreview===undefined?{}:{blockPreview}};
  assert.equal(check({kind:"blockHeader",value}),true,JSON.stringify(check.errors));
}
for(const blockPreview of [null,{...preview,bytes:[]},preview])
  assert.equal(check({kind:"layer",value:{common,blockPreview}}),false);
for(const bytes of [[-1],[256],[1.5]])
  assert.equal(check({kind:"blockHeader",value:{common,blockPreview:{...preview,bytes}}}),false);
assert.equal(check({kind:"blockHeader",value:{common,blockPreview:{sourceVersion:"AC1024",bytes:[]}}}),false);
let proto=0,graphql=0;
for(const [path,text] of changes) {
  if(path.endsWith(".proto")) {
    const {root}=protobuf.parse(text);
    const message=root.lookupType("DwgTableRecordValue");
    for(const input of [{common},{common,blockPreview:{...preview,bytes:[]}},{common,blockPreview:preview}]){
      const encoded=message.encode(message.fromObject(input)).finish();
      const output=message.toObject(message.decode(encoded),{arrays:true,json:true});
      assert.deepEqual(output.blockPreview,input.blockPreview,path);
      proto++;
    }
  } else if(path.endsWith(".graphql")) {
    const object=buildSchema(text).getType("DwgBlockPreview");
    const payload={unknown:null,empty:{...preview,bytes:[]},present:preview};
    const query=new GraphQLObjectType({name:"PreviewCheck",fields:Object.fromEntries(Object.entries(payload).map(([field,value])=>[field,{type:object,resolve:()=>value}]))});
    const result=graphqlSync({schema:new GraphQLSchema({query}),source:"{ unknown { sourceVersion bytes } empty { sourceVersion bytes } present { sourceVersion bytes } }"});
    assert.equal(result.errors,undefined,path);
    assert.deepEqual(JSON.parse(JSON.stringify(result.data)),payload,path);
    graphql++;
  }
}
assert.equal(proto,9);
assert.equal(graphql,3);
console.log("JSON validates block-only ownership and native octet widths; 9 Protobuf and 3 GraphQL projection checks passed");