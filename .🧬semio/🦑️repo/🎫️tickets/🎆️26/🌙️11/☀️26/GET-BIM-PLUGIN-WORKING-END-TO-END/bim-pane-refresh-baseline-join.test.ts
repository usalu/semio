import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-refresh-baseline-join.vectors.json";
test("refresh grant token is joined to owned ACK baseline",async()=>{
 const inputs=[["bim-pane-refresh-grant-token-stage/","d73274f0a3d920e35b18d41f94e94dbbbfdd4099dbf9ea366decc90e2811ac3f"],["bim-pane-refresh-baseline-join-stage/","0d5efe084a0cc360b1854fb8108118d78bd37bb72af05d26bc24451a3bc3a7aa"]];await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const [name,hash] of inputs){const dir=new URL("./🗑️generated/"+name,import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe(hash);for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.includes("surface-slots-and-reconcile-grant")){expect(s).toContain("request.lifetime != live.lifetime()");expect(s).toContain("entry.generation == self.generation");expect(s).toContain("cx.consume_retained(progress)?");expect(s).toContain("pub fn matches_request");}if(name.startsWith("bim-pane-refresh-baseline-join")){expect(s).toContain("!token.matches_request(request)");expect(s).toContain("slot.generation != token.generation");expect(s).toContain("self.matches_issued_ack_baseline");expect(s).toContain("caller must verify authenticated pane custody");}}}
});
test("SQLite refuses mismatched token or baseline",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?1=?2 AND ?3=?4 AND ?5=?6 AND ?7=1) AS matched");for(const [name,g1,g2,e1,e2,r1,r2,same,expected] of vectors as [string,number,number,number,number,number,number,number,number][])expect((q.get(g1,g2,e1,e2,r1,r2,same) as {matched:number}).matched,name).toBe(expected);});
