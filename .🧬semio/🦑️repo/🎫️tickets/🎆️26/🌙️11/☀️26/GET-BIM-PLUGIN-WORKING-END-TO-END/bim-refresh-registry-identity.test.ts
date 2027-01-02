import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-registry-identity.vectors.json";
test("registry completion authority is funded, unique and version-scoped",async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-registry-identity-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("1ba14c1cb08e45a2a100d4460f3c223f770fa99511f64d228a61d339d78c3434");
 const rows=JSON.parse(raw.toString()).changes;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 const sources=rows.map((row:{after:string})=>{const b=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(b,"hex")).toBe(row.after);const tree=parser.parse(b.toString());expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();return b.toString();});const [n,r]=sources;
 for(const x of ["refresh_identity:u64","refresh_identity:0","AtomicU64::new(1)","value.checked_add(1)","#[cfg(not(target_has_atomic = \"64\"))]","fn next_refresh_identity() -> Option<u64> { None }"])expect(r).toContain(x);
 for(const x of ["const GLOBAL_REFRESH_COMPLETION_ENABLED: bool = false;", "proof.registry != registry.refresh_identity", "registry.refresh_identity!=0 && proof.registry==registry.refresh_identity && proof.version==registry.version"])expect(n).toContain(x);
 const a=n.indexOf("if self.admission.is_none(){let mut grant="),z=n.indexOf("self.admission.drive",a),unit=n.slice(a,z);
 expect(unit).toContain("if paid(cx,grant)?");expect(unit).toContain("registry.admit_refresh_identity()");expect(unit.indexOf("if paid(cx,grant)?")).toBeLessThan(unit.indexOf("registry.admit_refresh_identity()"));
});
test("registry oracle requires assigned identity and unchanged version",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 != 0 AND ?1 = ?2 AND ?3 = ?4) AS ok");for(const [name,a,b,x,y,expected] of vectors as [string,number,number,number,number,number][])expect((q.get(a,b,x,y) as {ok:number}).ok,name).toBe(expected);});
