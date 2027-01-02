import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-reconcile-completion.vectors.json";
test("completion is funded after ready and root match is independently required",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-reconcile-completion-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("a46ba0071f765754c2ac7182fd6530d97bbc5b915c80eea1e38ba625af0fa96a");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.includes("tracker-drive-and-work-predicates")){let i=s.indexOf("Ok(SurfaceReconcileOutputTransfer::Empty) =>");let x=s.slice(i,s.indexOf("Ok(SurfaceReconcileOutputTransfer::Pending)",i));expect(x).toContain("progress.fits(cx.retained_grant())");expect(x).toContain("slot.completed_noop = Some(slot.generation)");expect(x.indexOf("output.closing = true")).toBeLessThan(x.indexOf("cx.consume_retained(progress)?"));}if(row.path.includes("ready-patches-and-publication-acks")){expect(s).toContain("slot.completed_noop != Some(current_generation)");expect(s).toContain("reconciler.document_root_matches(baseline)");expect(s).toContain("A match alone does not prove a fresh render");}}
});
test("SQLite refuses empty-only and unrelated generations",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1 AND ?2 AND ?3) AS matched");for(const [name,completed,same,exact,expected] of vectors as [string,boolean,boolean,boolean,boolean][])expect(Boolean((q.get(+completed,+same,+exact) as {matched:number}).matched),name).toBe(expected);});
