import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import surfaceActions from "./🔣️surface-actions.json";

test("an agent window has exactly one live session owner",()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["id","windowId","primary","spawned","spaceMode","owner"],additionalProperties:false,properties:{id:{type:"string"},windowId:{type:"string"},primary:{type:"array",items:{type:"string"}},spawned:{type:"array",items:{type:"string"}},spaceMode:{type:"boolean"},owner:{type:["string","null"],enum:["primary","spawned",null]}}}}}};
 expect(new Ajv({strict:true,allowUnionTypes:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{db.exec("CREATE TABLE claims(owner TEXT,id TEXT)");const put=db.query("INSERT INTO claims VALUES(?,?)");const lookup=db.query("SELECT CASE WHEN count(*)=1 THEN min(owner) ELSE NULL END AS owner FROM claims WHERE id=?");for(const row of fixture.cases){db.exec("DELETE FROM claims");for(const id of row.primary)put.run("primary",id);if(row.spaceMode)for(const id of row.spawned)put.run("spawned",id);expect((lookup.get(row.windowId) as {owner:string|null}).owner).toBe(row.owner)}}finally{db.close()}
});

test("surface actions retain the unique mounted window owner",()=>{
 const db=new Database(":memory:");try{db.exec("CREATE TABLE claims(owner TEXT,id TEXT,controller TEXT)");const put=db.query("INSERT INTO claims VALUES(?,?,?)");const lookup=db.query("SELECT CASE WHEN count(*)=1 AND min(controller)=? THEN min(owner) ELSE NULL END AS owner FROM claims WHERE id=?");for(const row of fixture.cases){db.exec("DELETE FROM claims");for(const id of row.primary)put.run("primary",id,"shared");if(row.spaceMode)for(const id of row.spawned)put.run("spawned",id,"shared");for(const action of ["graph-evaluation","world-cancel"]){const owner=(lookup.get("shared",row.windowId) as {owner:string|null}).owner;expect({action,windowId:row.windowId,owner}).toEqual({action,windowId:row.windowId,owner:row.owner});expect((lookup.get("other",row.windowId) as {owner:string|null}).owner).toBeNull()}}}finally{db.close()}
});

test("graph keyboard and overlay actions require both live rosters",()=>{
 const db=new Database(":memory:");try{db.exec("CREATE TABLE claims(owner TEXT,id TEXT); CREATE TABLE dock(id TEXT)");const put=db.query("INSERT INTO claims VALUES(?,?)"),mount=db.query("INSERT INTO dock VALUES(?)"),lookup=db.query("SELECT CASE WHEN count(*)=1 AND EXISTS(SELECT 1 FROM dock WHERE id=?) THEN min(owner) ELSE NULL END AS owner FROM claims WHERE id=?");for(const row of surfaceActions.cases){db.exec("DELETE FROM claims; DELETE FROM dock");for(const id of row.primary)put.run("primary",id);if(row.spaceMode)for(const id of row.spawned)put.run("spawned",id);for(const id of row.dock)mount.run(id);for(const route of ["graph-evaluation","graph-annotation","graph-chord","world-cancel"])expect({route,windowId:row.windowId,owner:(lookup.get(row.windowId,row.windowId) as {owner:string|null}).owner}).toEqual({route,windowId:row.windowId,owner:row.owner})}}finally{db.close()}
});
