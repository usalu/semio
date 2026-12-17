import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";

test("an agent window has exactly one live session owner",()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["id","windowId","primary","spawned","spaceMode","owner"],additionalProperties:false,properties:{id:{type:"string"},windowId:{type:"string"},primary:{type:"array",items:{type:"string"}},spawned:{type:"array",items:{type:"string"}},spaceMode:{type:"boolean"},owner:{type:["string","null"],enum:["primary","spawned",null]}}}}}};
 expect(new Ajv({strict:true,allowUnionTypes:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{db.exec("CREATE TABLE claims(owner TEXT,id TEXT)");const put=db.query("INSERT INTO claims VALUES(?,?)");const lookup=db.query("SELECT CASE WHEN count(*)=1 THEN min(owner) ELSE NULL END AS owner FROM claims WHERE id=?");for(const row of fixture.cases){db.exec("DELETE FROM claims");for(const id of row.primary)put.run("primary",id);if(row.spaceMode)for(const id of row.spawned)put.run("spawned",id);expect((lookup.get(row.windowId) as {owner:string|null}).owner).toBe(row.owner)}}finally{db.close()}
});
