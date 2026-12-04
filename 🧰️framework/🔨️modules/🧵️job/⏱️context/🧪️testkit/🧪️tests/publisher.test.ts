import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./publisher.schema.json";
import cases from "./publisher.json";
test("publisher refusal handshake",()=>{expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);const db=new Database(":memory:");try{const query=db.query("SELECT (? OR ?) AS first, ? AS second");for(const row of cases){const result=query.get(+row.request,+row.general,+row.general) as {first:number;second:number};expect(Boolean(result.first)).toBe(row.afterFirst);expect(Boolean(result.second)).toBe(row.afterSecond)}}finally{db.close()}});
