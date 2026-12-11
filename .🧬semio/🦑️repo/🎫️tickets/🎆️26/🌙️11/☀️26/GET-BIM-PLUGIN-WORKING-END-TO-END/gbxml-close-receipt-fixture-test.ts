import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import Ajv from "ajv";

const schema=JSON.parse(await readFile(new URL("./gbxml-close-receipt-schema.json",import.meta.url),"utf8")),fixture=JSON.parse(await readFile(new URL("./gbxml-close-receipt-fixture.json",import.meta.url),"utf8"));
const validate=new Ajv({strict:false}).compile(schema);if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
const db=new Database(":memory:");try{
 const oracle=db.query("select count(*)=0 as valid from json_each(?1) b join json_each(?2) a on b.key=a.key join json_each(?3) r0 on b.key=r0.key join json_each(?4) r1 on b.key=r1.key join json_each(?5) w on b.key=w.key where max(0,a.value-max(0,r1.value-r0.value))<b.value or w.value < max(0,a.value-max(0,r1.value-r0.value))-b.value");
 for(const row of fixture.cases){const result=oracle.get(...[row.before,row.after,row.reservedBefore,row.reservedAfter,row.whole].map(JSON.stringify)) as {valid:number};if(Boolean(result.valid)!==row.valid)throw Error("SQLite receipt oracle mismatch: "+row.name);}
 console.log("fixture cases validated:",fixture.cases.length);
}finally{db.close();}
