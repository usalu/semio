import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-global-view-coherence.vectors.json";
test("coherence only accepts retained original identity and is disabled",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-global-view-coherence-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("91ca9684fbea6d1ba1336038a4dd73a9068ac78cf839787fc6ead4cb17cca992");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.endsWith("refresh-coherence.rs")){expect(source).toEqual(readFileSync(new URL("./bim-pane-global-view-coherence.rs",import.meta.url)));expect(s).toContain("const PANE_GLOBAL_COHERENCE_ENABLED: bool = false");expect(s).toContain("if !PANE_GLOBAL_COHERENCE_ENABLED { return Ok(Denied); }");expect(s).toContain("Arc::ptr_eq(left, right)");expect(s).toContain("witness.version != registry.version");expect(s).toContain("No production constructor exists");}else expect(s).toContain("pub mod refresh_coherence;");}
});
test("SQLite refuses same-valued distinct sources and stale authority",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1=1 AND ?2=?3 AND ?4=?5 AND ?6=?7 AND ?8=?9 AND ?10=?11 AND ?12=?13) AS matched");for(const [name,enabled,v1,v2,a1,a2,i1,i2,g1,g2,k1,k2,r1,r2,expected] of vectors as [string,boolean,number,number,number,number,number,number,number,number,number,number,number,number,boolean][])expect(Boolean((q.get(+enabled,v1,v2,a1,a2,i1,i2,g1,g2,k1,k2,r1,r2) as {matched:number}).matched),name).toBe(expected);});
