import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";

test("only unique IDs created in the committed dock receive ownership",()=>{
 const words={type:"array",items:{type:"string"}};
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["id","existing","before","committed","rebuilt","expected"],additionalProperties:false,properties:{id:{type:"string"},existing:words,before:words,committed:words,rebuilt:{type:"boolean"},expected:words}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{db.exec("CREATE TABLE old(id TEXT); CREATE TABLE before_ids(id TEXT); CREATE TABLE committed(id TEXT)");const put=(table:string,values:string[])=>{const q=db.query(`INSERT INTO ${table} VALUES(?)`);for(const value of values)q.run(value)};const query=db.query("SELECT id FROM committed GROUP BY id HAVING count(*)=1 AND (?1 OR id NOT IN (SELECT id FROM before_ids) OR id IN (SELECT id FROM old)) ORDER BY id");for(const row of fixture.cases){db.exec("DELETE FROM old; DELETE FROM before_ids; DELETE FROM committed");put("old",row.rebuilt?[]:row.existing);put("before_ids",row.before);put("committed",row.committed);expect(query.all(row.rebuilt?1:0).map((value:any)=>value.id)).toEqual(row.expected)}}finally{db.close()}
});
