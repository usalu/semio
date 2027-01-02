import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import vectors from "./bim-global-refresh-completion.vectors.json";
test("disabled surface record follows owned refresh branches", async () => {
 const dir = new URL("./🗑️generated/bim-global-refresh-completion-stage/", import.meta.url);
 const raw = readFileSync(new URL("review.json", dir));
 expect(Bun.SHA256.hash(raw,"hex")).toBe("3d570eb24b5f95d893a78585587cdf918f79fe6459ec68ea526b3f9dd7408480");
 const row=JSON.parse(raw.toString()).changes[0], bytes=readFileSync(new URL(row.after,dir));
 expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);
 const s=bytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));const tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();
 for(const x of ["const GLOBAL_REFRESH_COMPLETION_ENABLED: bool = false;", "proof.registry != registry as *const _ as usize || proof.version != registry.version", "if GLOBAL_REFRESH_COMPLETION_ENABLED && self.scope.is_none() && !registry.leases_exhausted", "proof.version=version", "proof.installed=true", "proof.returned=Arc::as_ptr(&lease.0) as usize==proof.source", "else if view.is_some(){self.completion=None", "self.validate(cx)?;self.completion=None;self.closing=true", "proof.installed && proof.returned"]) expect(s).toContain(x);
 const a=s.indexOf("fn completed_global_source("),b=s.indexOf("fn close_projection_cursor(",a), f=s.slice(a,b);
 expect(f).toContain("if !GLOBAL_REFRESH_COMPLETION_ENABLED || cx.is_cancelled() || !self.ready()");
 expect(f).toContain("proof.version==registry.version && proof.source==Arc::as_ptr(source) as usize");
});
test("completion model rejects incomplete, cancelled and competing refreshes",()=>{
 using db=new Database(":memory:");
 const q=db.query("SELECT (?1 AND ?2 AND ?3 AND NOT ?4 AND NOT ?5) AS ready");
 for(const [name,admitted,installed,returned,cancelled,competing,expected] of vectors as [string,number,number,number,number,number,number][]){expect((q.get(admitted,installed,returned,cancelled,competing) as {ready:number}).ready,name).toBe(expected);}
});
