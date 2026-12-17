import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./direct-pin.schema.json" with {type:"json"};
import cases from "./direct-pin.json" with {type:"json"};
import {directSnapshotPinEnvironmentV1} from "../../🏗️composition/🌐️host/🟨️.mjs";

test("only a matching direct snapshot host inherits its complete pin",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:"),digest="a".repeat(64),group="b".repeat(64),marker="sha256:"+"c".repeat(64);
 try{for(const row of cases){
  const environment={SEMIO_SOURCE_SNAPSHOT:row.marker?marker:undefined,SEMIO_SEALED_PARTITION_PIN:row.token?"12345678-1234-1234-1234-123456789abc":undefined,SEMIO_SEALED_PARTITION_ROOT:row.root?"/live":"/foreign",SEMIO_SEALED_PARTITION_DIGEST:row.group?group:undefined,SEMIO_SEALED_DOOR_DIGEST:row.door?digest:undefined,SEMIO_HOST_CAPACITY_GRANT:"secret"};
  const actual=directSnapshotPinEnvironmentV1({environment,cwd:"/snapshot",implementation:row.implementation?digest:"d".repeat(64),required:row.required,origin:()=>row.origin?{digest:marker,liveRoot:"/live",snapshotRoot:"/snapshot"}:undefined,physical:(path:string)=>path});
  const oracle=db.query("SELECT ? AND ? AND ? AND ? AND ? AND ? AND ? AND NOT ? AS accepted").get(...[row.marker,row.token,row.root,row.group,row.door,row.implementation,row.origin,row.required].map(Number)) as {accepted:number};
  expect(Object.keys(actual).length===4,row.name).toBe(row.accepted);expect(row.accepted,row.name).toBe(Boolean(oracle.accepted));expect(actual.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
 }}finally{db.close();}
});
