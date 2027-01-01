/** ⚖️ Checks the persisted membership-generation read independently of workspace activity. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./ifc-hub-membership-generation.json";
import schema from "./ifc-hub-membership-generation.schema.json";

const directory="🌎️hub/📇️directory";
const query=async(backend:string)=> {
 const file=await Bun.file(directory+"/"+backend+"/🏘️spaces/🦀️.rs").text();
 const body=file.slice(file.indexOf("async fn membership_generation("));
 const sql=body.match(/"(SELECT MAX\(seq\)[^"]+)"/u)?.[1];
 expect(sql).toBeDefined();
 return sql!;
};

test("the SQL backends retain exact member revocations across document-only commits",async()=>{
 expect(new Ajv({strict:false}).validate(schema,rows)).toBe(true);
 const [sqlite,postgres]=await Promise.all([query("🪶️sqlite"),query("🐘️postgres")]);
 expect(postgres).toBe(sqlite);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE hub_directory_event(seq INTEGER PRIMARY KEY, space_id TEXT, user_id TEXT, kind TEXT)");
  const insert=db.prepare("INSERT INTO hub_directory_event VALUES (?1,?2,?3,?4)");
  const schemaSource=await Bun.file(directory+"/🪶️sqlite/🗃️table-schema/🦀️.rs").text();
  const indexes=schemaSource.match(/CREATE INDEX IF NOT EXISTS idx_directory_(?:member_event|space_authority_event)[^;]+;/gu);
  expect(indexes).toHaveLength(2);
  db.exec(indexes!.join("\n"));
  const plan=db.query<{detail:string},[string,string]>("EXPLAIN QUERY PLAN "+sqlite).all("model","a").map(row=>row.detail).join("\n");
  expect(plan).toContain("idx_directory_member_event");
  expect(plan).toContain("idx_directory_space_authority_event");
  const read=db.prepare<{generation:number|null},[string,string]>(sqlite);
  for(const [seq,space,user,kind,a,b] of rows){
   insert.run(seq,space,user,kind);
   expect(read.get("model","a")?.generation??0).toBe(a);
   expect(read.get("model","b")?.generation??0).toBe(b);
  }
  expect(read.get("other","a")?.generation).toBe(4);
 }finally{db.close();}
});
