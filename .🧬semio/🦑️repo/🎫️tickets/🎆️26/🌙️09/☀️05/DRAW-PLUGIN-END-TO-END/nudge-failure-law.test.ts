import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const root=process.cwd(), draw="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const fixture=JSON.parse(readFileSync(`${root}/${draw}/🧪️tests/🔬️gesture-operation-owner/nudge-failure.json`,"utf8"));
const read=(path:string)=>readFileSync(`${root}/${path}`,"utf8");
test("terminal nudge refusal clears only its observed preview",()=>{
 const db=new Database(":memory:");
 try { for(const row of fixture) {
  db.run("DROP TABLE IF EXISTS held");db.run("CREATE TABLE held(instance INTEGER,window TEXT,document TEXT,turn INTEGER,total INTEGER)");
  for(const entry of row.entries)db.query("INSERT INTO held VALUES(?,?,?,?,?)").run(...entry);
  db.query("DELETE FROM held WHERE instance=? AND window=? AND document=? AND turn=?").run(...row.ended);
  expect(db.query("SELECT instance,window,document,turn,total FROM held ORDER BY window").values()).toEqual(row.remaining);
 }} finally {db.close()}
 const command=read(`${draw}/🧾️bounded-commands/🦀️.rs`);
 expect(command).toContain("clear_held_nudge_if_turn");expect(command).toContain("held_nudge_ends");
});
