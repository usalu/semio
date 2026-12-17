import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import schema from "./bim-ordinary-inventory.schema.json" with {type:"json"};
import fixture from "./bim-ordinary-inventory.vectors.json" with {type:"json"};
import {validateOrdinaryInventoryV1,checkOrdinaryStageSourceOnlyV1} from "./bim-stage-binding.mjs";

const digest=value=>createHash("sha256").update(value).digest("hex");
const schemaAccepts=new Ajv().compile(schema);

for(const {id,ok,schemaOk} of fixture.cases)test("ordinary inventory " + id,()=>{
  const rows=Object.entries(fixture.payloads).map(([path,value])=>[path,digest("pre " + value),digest(value),"review"]);
  const classes={...fixture.classes};
  const source=new Map(rows.map(([path,,post])=>[path,post]));
  if(id==="duplicate-path")rows[1][0]=rows[0][0];
  if(id==="relative-escape")rows[0][0]="../escape";
  if(id==="invalid-digest")rows[0][2]="bad";
  if(id==="missing-class")delete classes[rows[0][0]];
  if(id==="changed-class")classes[rows[1][0]]="runtime";
  if(id==="changed-host-source")source.set(rows[1][0],"0".repeat(64));
  assert.equal(schemaAccepts(rows),schemaOk);
  const bytes=Buffer.from(JSON.stringify(rows)),contract={
    inventorySha256:digest(bytes),classesSha256:digest(JSON.stringify(Object.entries(fixture.classes))),count:rows.length,classes
  };
  const verify=()=>{
    const input=id==="changed-bytes"?Buffer.concat([bytes,Buffer.from(" ")]):bytes;
    const stage=id==="unpinned-stage"?{files:[],inputs:[]}:validateOrdinaryInventoryV1(input,contract);
    checkOrdinaryStageSourceOnlyV1(stage,contract,source);
    assert.ok(Object.isFrozen(stage)&&Object.isFrozen(stage.files)&&stage.files.every(Object.isFrozen));
  };
  if(ok)assert.doesNotThrow(verify);
  else assert.throws(verify);
});
