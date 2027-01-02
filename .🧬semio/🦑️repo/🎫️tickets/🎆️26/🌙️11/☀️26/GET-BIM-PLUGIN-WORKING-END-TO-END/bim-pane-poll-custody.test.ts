import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-poll-custody.vectors.json";
test("fixed owned slot is staged behind disabled scheduler",async()=>{
 const dir=new URL("./🗑️generated/bim-pane-poll-custody-stage/",import.meta.url), b=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(b,"hex")).toBe("65bee8fbe791fb8073533a0f593492f509d2536024c4689e4f9ef015e3a78934");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
 for(const row of JSON.parse(b.toString()).changes){const source=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const s=source.toString(),tree=parser.parse(s);expect(tree?.rootNode.hasError()).toBe(false);tree?.delete();if(row.path.endsWith("pane-poll-custody.rs")){expect(source).toEqual(readFileSync(new URL("./bim-pane-poll-custody.rs",import.meta.url)));expect(s).toContain("held: Option<(PanePollFact, PanePollState)>");expect(s).not.toContain("Applied");}else {expect(s).toContain("const PANE_POLL_SCHEDULER_ENABLED: bool = false");expect(s).toContain("mod pane_poll_custody;");}}
});
test("SQLite oracle retains exact retries and cannot issue a terminal after fence",()=>{
 using db=new Database(":memory:");db.exec("CREATE TABLE slot(activation INTEGER,instance INTEGER,guest INTEGER,seq INTEGER,epoch INTEGER,window TEXT,kind_id TEXT,kind TEXT,state TEXT)");const get=db.query("SELECT * FROM slot");const put=db.query("INSERT INTO slot VALUES (?,?,?,?,?,?,?,?,?)");const update=db.query("UPDATE slot SET state='fenced'");
 for(const [op,la,li,lg,a,i,g,seq,epoch,window,kindId,kind,expected] of vectors as [string,number,number,number,number,number,number,number,number,string,string,string,string][]) {let current=get.get() as any;let result;if(la!==a||li!==i||lg!==g)result="foreign";else if(!current){if(kind!=="mount"||seq!==1||epoch===0)result="invalid";else{put.run(a,i,g,seq,epoch,window,kindId,kind,"pending");result="enqueued";}}else {const same=current.activation===a&&current.instance===i&&current.guest===g&&current.seq===seq&&current.epoch===epoch&&current.window===window&&current.kind_id===kindId&&current.kind===kind;if(op==="fence"&&same&&current.state==="pending"){update.run();result="fenced";}else if(same)result="retry-"+current.state;else if(current.activation===a&&current.instance===i&&current.guest===g&&current.window!==window)result="busy";else result="conflict";}expect(result).toBe(expected);}
});
