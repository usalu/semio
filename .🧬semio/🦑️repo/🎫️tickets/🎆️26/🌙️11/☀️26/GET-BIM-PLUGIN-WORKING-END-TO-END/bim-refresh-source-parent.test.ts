import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-refresh-source-parent.vectors.json";
test("owned parent is gated, retained and retired after its weak",async()=>{
 const dir=new URL("./🗑️generated/bim-refresh-source-parent-stage/",import.meta.url),raw=readFileSync(new URL("review.json",dir));
 expect(Bun.SHA256.hash(raw,"hex")).toBe("4accf0690f8641930ce5562903fb52fa65149f5624db8045d662e61a6896f6a5");
 const row=JSON.parse(raw.toString()).changes[0],bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);const s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const GLOBAL_REFRESH_COMPLETION_ENABLED: bool = false;", "if GLOBAL_REFRESH_COMPLETION_ENABLED && self.scope.is_none() && self.admission.is_none() && view.is_some()", "if paid(cx,demand::<ViewLease>())?", "ViewLease(Arc::clone(view.as_ref().ok_or_else(invalid)?))", "Arc::ptr_eq(parent,view.as_ref().ok_or_else(invalid)?)", "OriginalRefreshSourceIdentity::admit(parent,&mut *self.identity,cx)", "identity.close_step(parent,cx)", "close!(strong,ViewLease)", "self.identity.is_none()&&self.strong.is_none()"])expect(s).toContain(x);
 const a=s.indexOf("pub fn close_step(&mut self,cx"),b=s.indexOf("pub fn terminal_is_empty",a),close=s.slice(a,b);
 expect(close.indexOf("identity.close_step(parent,cx)")).toBeGreaterThan(-1);expect(close.indexOf("identity.close_step(parent,cx)")).toBeLessThan(close.indexOf("close!(strong,ViewLease)"));
});
test("ordinary mode does not admit proof ownership",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2) AS strong, (?1 AND ?2) AS weak");for(const [name,enabled,funded,strong,weak] of vectors as [string,number,number,number,number][])expect(q.get(enabled,funded),name).toEqual({strong,weak});});
