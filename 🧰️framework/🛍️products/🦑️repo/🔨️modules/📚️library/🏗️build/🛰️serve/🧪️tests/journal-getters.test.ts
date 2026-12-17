import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";

test("native serve consumers use the journal's read-only observation methods",()=>{
 const core=readFileSync(new URL("../🧮️core/🦀️.rs",import.meta.url),"utf8"),command=readFileSync(new URL("../⌨️command/🦀️.rs",import.meta.url),"utf8"),logs=readFileSync(new URL("../⌨️command/📜️logs/🦀️.rs",import.meta.url),"utf8");
 using db=new Database(":memory:");const rows=db.query("SELECT value AS name FROM json_each(?1)").all(JSON.stringify(["name","phase","url","log_bytes","exit_code","failure","first_failure","log_file"])) as {name:string}[];
 for(const {name}of rows){expect(core).toContain(`pub(super) fn ${name}(&self)`);expect(command+logs).not.toMatch(new RegExp(`record\\.${name}\\b(?!\\s*\\()`));}
});
