import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
import vector from "./bim-section-outline-candidates.vectors.json" with {type:"json"};
import schema from "./bim-section-outline-candidates.schema.json" with {type:"json"};
import review from "./bim-section-outline-candidates-review.json" with {type:"json"};

test("retained candidates match the independent SQLite shape oracle",()=>{
 expect(new Ajv().validate(schema,vector)).toBe(true);
 using db=new Database(":memory:");
 db.run("create table shape (id text, category text, variant text, host text)");
 const put=db.prepare("insert into shape values (?, ?, ?, ?)");
 for(const row of vector.regions)put.run(row.id,"region",row.kind,"");
 for(const row of vector.edges)put.run(row.id,"edge",row.style,"");
 for(const row of vector.holes)put.run(row.id,"hole","",row.host);
 for(const id of vector.rooms)put.run(id,"room","","");
 db.run("create table hidden (id text primary key)");
 for(const id of vector.hidden)db.run("insert into hidden values (?)",[id]);
 const rows=db.query("select distinct s.id from shape s where s.id not in (select id from hidden) and ((s.category = 'region' and s.variant != 'datum') or (s.category = 'edge' and s.variant not in ('datum','hidden')) or s.category = 'room' or (s.category = 'hole' and exists(select 1 from shape h where h.id=s.host and h.category='region' and h.variant != 'datum' and h.id not in (select id from hidden)))) order by s.id").all() as {id:string}[];
 expect(rows.map(row=>row.id)).toEqual(vector.expected);
});

test("review pins exact staged Section objects and the candidate accessor parses",async()=>{
 const ticket=import.meta.dir,objects=join(ticket,"🗑️generated","section-outline-objects");
 expect(review.changes).toHaveLength(3);
 for(const row of review.changes)expect(Bun.SHA256.hash(readFileSync(join(objects,row.after)),"hex")).toBe(row.after);
 expect(Bun.SHA256.hash(readFileSync(join(ticket,"bim-section-outline-candidates.vectors.json")),"hex")).toBe(review.changes[2]!.after);
 await Parser.init({locateFile:()=>join(process.cwd(),"node_modules/web-tree-sitter/tree-sitter.wasm")});
 const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(process.cwd(),"node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of review.changes.slice(0,2)){const tree=parser.parse(readFileSync(join(objects,row.after),"utf8"));expect(tree.rootNode.hasError()).toBe(false);}
 const source=readFileSync(join(objects,review.changes[0]!.after),"utf8");
 expect(source).toContain("self.by_element.keys().map(String::as_str)");
});
