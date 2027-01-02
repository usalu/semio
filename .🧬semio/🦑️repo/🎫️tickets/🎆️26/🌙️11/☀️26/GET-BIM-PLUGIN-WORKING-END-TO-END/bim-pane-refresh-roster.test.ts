import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-refresh-roster.vectors.json";
test("original view roster is traversed incrementally without installing a surface",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-refresh-roster-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("01cc5c83ab4f93432712ca51094368ce82a46e9cebf106ad8ed998e2d22e915c");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.endsWith("refresh-roster.rs")){expect(source).toEqual(readFileSync(new URL("./bim-pane-refresh-roster.rs",import.meta.url)));expect(s).toContain("if cx.is_cancelled() { return Ok(Cancelled); }");expect(s).toContain("cx.consume_retained(progress)?; cx.consume_fuel(1);");expect(s).toContain("self.found.replace(self.row).is_some()");expect(s).not.toContain(".insert(");}else expect(s).toContain("pub mod refresh_roster;");}
});
test("SQLite validates exact selected pane and unique kind",()=>{using db=new Database(":memory:");db.exec("CREATE TABLE roster(id TEXT,kind TEXT)");const put=db.query("INSERT INTO roster VALUES (?,?)"),q=db.query("SELECT count(*) AS total,sum(kind=?2) AS matching FROM roster WHERE id=?1");for(const [name,selected,window,kind,rows,expected] of vectors as [string,string,string,string,string[][],boolean][]) {db.exec("DELETE FROM roster");for(const [id,k] of rows)put.run(id,k);const row=q.get(window,kind) as {total:number,matching:number};expect(selected===window&&row.total===1&&row.matching===1,name).toBe(expected);}});
