import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
const root=import.meta.dirname, gen=join(root,"\u{1f5d1}\uFE0Fgenerated"), objects=join(gen,"sheet-objects");
const read=(p:string)=>readFileSync(p), hash=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
test("key-only turns avoid visibility construction without changing the later pass",()=>{
 const {cases}=JSON.parse(read(join(root,"bim-section-key-visibility-fastpath.vectors.json")).toString());
 const db=new Database(":memory:");try{
  const query=db.query("SELECT CAST(json_extract(value,'$.passes') AS INTEGER) AS builds, CAST(json_extract(value,'$.keyChunks') AS INTEGER) AS copied FROM json_each(?) ORDER BY CAST(key AS INTEGER)");
  const oracle=query.all(JSON.stringify(cases)) as {builds:number,copied:number}[];
  for(const [i,c] of cases.entries()){
   const turns=[...Array(c.keyChunks).fill("key"),...Array(c.passes).fill("scan")];
   const builds=turns.filter(turn=>turn==="scan").length;
   expect(builds).toBe(c.expectedVisibilityBuilds);expect(builds).toBe(oracle[i].builds);expect(turns.filter(turn=>turn==="key").length).toBe(oracle[i].copied);
  }
  expect(cases[2].keyChunks+cases[2].passes).toBe(18);expect(cases[2].expectedVisibilityBuilds).toBe(1);
 }finally{db.close()}
});
test("pinned r04 only moves the existing pending-key check before visibility setup",async()=>{
 const anchor=read(join(gen,"bim-release-review-r04.json"));expect(hash(anchor)).toBe("6d890799082d45687ef51de087c55554158268ae5e75226fca6dff1d9f7fc4fc");
 const row=JSON.parse(read(join(root,"bim-section-key-visibility-fastpath-review.json")).toString()).changes[0];
 expect(JSON.parse(anchor.toString()).changes.find((r:any)=>r.path===row.path).after).toBe(row.before);
 const before=read(join(objects,row.before)).toString(),after=read(join(objects,row.after)).toString();expect(hash(before)).toBe(row.before);expect(hash(after)).toBe(row.after);
 const begin="            let config = &request.config;\n", middle="            let work = job.pick.get_or_insert_with(section::pick::SectionPickWork::cold);\n", end="            for _ in 0..256 {";
 const start=before.indexOf(begin,before.indexOf("pub fn advance_section_outline")), pivot=before.indexOf(middle,start), stop=before.indexOf(end,pivot);
 expect(start).toBeGreaterThan(-1);expect(pivot).toBeGreaterThan(start);expect(stop).toBeGreaterThan(pivot);
 const config=before.slice(start,pivot),quote=before.slice(pivot,stop);
 expect(quote).toContain("if let Some(quote) = work.outline_insert_quote(OUTLINE_KEY_BODY_BYTES)?");
 expect(quote).toContain("return Ok(if progressed { Progress } else { Pending });");
 expect(after).toBe(before.slice(0,start)+quote+config+before.slice(stop));
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));const tree=parser.parse(after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();parser.delete();
});
