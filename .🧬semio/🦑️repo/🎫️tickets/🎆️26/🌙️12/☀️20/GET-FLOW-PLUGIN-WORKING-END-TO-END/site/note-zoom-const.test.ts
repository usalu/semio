import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
test("Note camera zoom preserves its bounded path default",()=>{
 const source=readFileSync("✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs","utf8"),db=new Database(":memory:");
 try{const fields=source.match(/#\[serde\(default = "default_zoom"\)\]\s*#\[value\(default = "default_zoom"\)\]\s*pub zoom: f64/u);expect(fields).not.toBeNull();const declaration=source.match(/pub const fn default_zoom\(\) -> f64\s*\{\s*(\d+\.\d+)\s*\}/u);expect(declaration).not.toBeNull();const oracle=db.query("SELECT CAST(?1 AS REAL) AS zoom").get("1.0") as {zoom:number};expect(Number(declaration![1])).toBe(oracle.zoom)}finally{db.close()}
});
