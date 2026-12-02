import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import fixture from "./puzzle-codec-fixture.json" with {type:"json"};
test("codec simplification retains precision and each original binary projection",()=>{
 const base=resolve("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"),binary=readFileSync(resolve(base,"💾️binary/🧬️mutations/🦀️.rs"),"utf8"),text=readFileSync(resolve(base,"📝️text/🧬️mutations/🦀️.rs"),"utf8"),start=text.indexOf("pub fn puzzle2d_declared_precision"),end=text.indexOf("\n}\n}",start)+2,body=text.slice(start,end),actual=[...binary.matchAll(/Puzzle2dMutation::(\w+)\(value\) => source\(value\)/gu)].map(match=>match[1]),sql=new Database(":memory:");
 try{expect(binary).not.toContain("mod mutations_codec");expect(text).not.toContain("mod mutations_codec");expect(createHash("sha256").update(body).digest("hex")).toBe(fixture.precisionSha256);const rows=sql.query("select value from json_each(?) order by cast(key as integer)").all(JSON.stringify(fixture.variants)) as {value:string}[];expect(actual).toEqual(rows.map(row=>row.value));expect(binary).toContain("dsl::variants_binary::encode_tagged_op");expect(binary).toContain("dsl::variants_binary::decode_tagged_op");expect(text).toContain("impl protocol::OpText for Puzzle2dMutation");}finally{sql.close();}
});
