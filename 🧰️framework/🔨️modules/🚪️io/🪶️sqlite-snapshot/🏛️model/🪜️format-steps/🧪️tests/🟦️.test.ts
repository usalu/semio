import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {parseSqliteDatabaseSchema,readSqliteFormatSteps,requireAdditiveSqliteFormat,writeSqliteFormatSteps} from "../../../🟦️.ts";

test("format-step fixture agrees with SQLite and the TypeScript implementation",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);requireAdditiveSqliteFormat(...fixture.steps as [string,string]);
 for(const row of fixture.cases){
  const db=new Database(":memory:");try{db.exec(fixture.steps[1]!);db.query("insert into sample values(1,?,?)").run(row.name,row.extra);const actual=db.query("select extra from sample where id=1").get() as {extra:string|null};
   const database=parseSqliteDatabaseSchema(fixture.steps[1]!);database.tables[0]!.rows.push({rowid:1n,values:[1n,row.name,actual.extra]});
   const packed=writeSqliteFormatSteps(database,fixture.steps,"format_step"),format=packed.tables.find(table=>table.name==="format_step");expect(format?Number(format.rows[0]!.values[1]):1).toBe(row.step);
   expect(readSqliteFormatSteps(packed,fixture.steps,"format_step").tables[0]!.rows[0]!.values[2]).toBe(row.extra);
  }finally{db.close();}
 }
});
