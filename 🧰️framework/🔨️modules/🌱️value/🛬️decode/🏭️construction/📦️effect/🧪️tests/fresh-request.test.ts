import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import law from "./fresh-request.json";
import schema from "./fresh-request.schema.json";
test("an armed receiving request rejects unarmed entry and sibling Work",()=>{expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);const db=new Database(":memory:");try{const row=db.query("SELECT ?1 AS accepted, ?2 AS calls, ?3 AS bound, ?4 AS cancelled, ?5 AS empty").get(Number(law.unarmedAccepted),law.unarmedCalls,Number(law.siblingBound),Number(law.siblingCancelled),Number(law.emptyAfterCancel));expect(row).toEqual({accepted:0,calls:0,bound:0,cancelled:0,empty:1})}finally{db.close()}});
