import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "../🧫️fixtures/cross-root.json";
import booleanCases from "../🧫️fixtures/boolean-roots.json";
import {duplicateBooleanOperandRepairs,duplicateTextPathRepairs} from "../../🟦️.ts";
test("cross-root text path repairs match shared cases and SQLite",()=>{
 const db=new Database(":memory:");try {
  db.run("CREATE TABLE ids(source TEXT, target TEXT, owner INTEGER, kind TEXT)");db.run("CREATE TABLE text(source TEXT, guide TEXT, owner INTEGER)");
  for(const row of cases){db.run("DELETE FROM ids");db.run("DELETE FROM text");
   row.roots.forEach((root:any,owner:number)=>{const copy=row.copies[owner]!;const visit=(node:any)=>{const target=copy.identities.find(id=>id.source===node.id)!.target;db.query("INSERT INTO ids VALUES (?,?,?,?)").run(node.id,target,owner,node.kind);if(node.kind==="text"&&node.path)db.query("INSERT INTO text VALUES (?,?,?)").run(node.id,node.path.layerId,owner);if(node.kind==="group")node.children.forEach(visit);};visit(root);});
   const pairs=db.query("SELECT text_id.target, guide_id.target FROM text JOIN ids text_id ON text_id.source=text.source JOIN ids guide_id ON guide_id.source=text.guide WHERE text.owner<>guide_id.owner AND guide_id.kind IN (\"path\",\"shape\") ORDER BY text.rowid").values();
   expect(duplicateTextPathRepairs(row.roots as any,row.copies as any)).toEqual(row.repairs);expect(pairs).toEqual(row.repairs.map(repair=>[repair.layerId,repair.path.layerId]));
  }
 }finally{db.close();}
});

test("SQLite duplicate batch can undo and replay its reference edits",()=>{
 const db=new Database(":memory:");try {
  db.run("CREATE TABLE original(id TEXT PRIMARY KEY,kind TEXT,owner INTEGER,guide TEXT)");db.run("CREATE TABLE ids(source TEXT PRIMARY KEY,target TEXT,owner INTEGER)");db.run("CREATE TABLE actual(id TEXT PRIMARY KEY,kind TEXT,guide TEXT)");
  for(const row of cases){db.run("DELETE FROM original");db.run("DELETE FROM ids");db.run("DELETE FROM actual");
   row.roots.forEach((root:any,owner:number)=>{const copy=row.copies[owner]!;const visit=(node:any)=>{db.query("INSERT INTO original VALUES (?,?,?,?)").run(node.id,node.kind,owner,node.path?.layerId??null);if(node.kind==="group")node.children.forEach(visit);};visit(root);for(const id of copy.identities)db.query("INSERT INTO ids VALUES (?,?,?)").run(id.source,id.target,owner);});
   db.run("INSERT INTO actual SELECT id,kind,guide FROM original");const before=db.query("SELECT * FROM actual ORDER BY id").values();
   const repairs=duplicateTextPathRepairs(row.roots as any,row.copies as any);
   const apply=()=>{db.run("INSERT INTO actual SELECT i.target,o.kind,CASE WHEN g.owner=o.owner THEN g.target ELSE o.guide END FROM original o JOIN ids i ON i.source=o.id LEFT JOIN ids g ON g.source=o.guide");for(const repair of repairs)db.query("UPDATE actual SET guide=? WHERE id=?").run(repair.path.layerId,repair.layerId);};
   db.run("SAVEPOINT original");apply();const after=db.query("SELECT * FROM actual ORDER BY id").values();
   const incorrect=db.query("SELECT count(*) FROM original t JOIN ids ti ON ti.source=t.id JOIN actual a ON a.id=ti.target LEFT JOIN ids gi ON gi.source=t.guide LEFT JOIN original g ON g.id=t.guide WHERE t.kind='text' AND a.guide IS NOT (CASE WHEN gi.owner=t.owner OR (gi.owner<>t.owner AND g.kind IN ('path','shape')) THEN gi.target ELSE t.guide END)").values()[0]![0];
   expect(incorrect).toBe(0);db.run("ROLLBACK TO original");expect(db.query("SELECT * FROM actual ORDER BY id").values()).toEqual(before);apply();expect(db.query("SELECT * FROM actual ORDER BY id").values()).toEqual(after);db.run("RELEASE original");
  }
 }finally{db.close();}
});


test("cross-root Boolean repairs preserve local and external references",()=>{
 for(const row of booleanCases){
  const copies=row.roots.map((root,index)=>({layerId:root.id,identities:row.assignments[index]!}));
  const repairs=duplicateBooleanOperandRepairs(row.roots as any,copies);
  expect(repairs).toEqual(row.gap?[{mutation:"replaceBooleanOperands",layerId:"b2",operands:row.expected}]:[]);
 }
});
