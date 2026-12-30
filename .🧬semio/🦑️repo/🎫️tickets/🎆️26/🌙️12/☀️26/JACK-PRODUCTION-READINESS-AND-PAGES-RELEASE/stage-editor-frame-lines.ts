import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cp, lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"), from=join(generated,"ly"), out=join(generated,"ma");
const editor="🧰️framework/🔨️modules/✍️editor";
const host=editor+"/⌨️host-impl/🦀️.rs",geometry=editor+"/🔤️text-geometry/🦀️.rs";
const fixture=editor+"/🧪️tests/frame-lines.json",oracle=editor+"/🧪️tests/frame-lines.test.ts";
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const stage=await readFile(join(from,"stage.json"));
assert.equal(sha(stage),"597e1f281b0c1e82005625ad5f8cc9fd7a94fe446e82876881422111feddd769");
for(const path of [fixture,oracle])await assert.rejects(lstat(path),{code:"ENOENT"});
const meta=JSON.parse(stage.toString("utf8"));
meta.id="ma";
meta.title="Use one line index throughout each editor frame";
const before=await readFile(join(from,"tree",host),"utf8"), positions=await readFile(join(from,"tree",geometry),"utf8");
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
let body=once(before,'    fn render_abs_range_highlight(&self, scene: &mut Scene, start: usize, end: usize, color: Color) {','    fn render_abs_range_highlight(&self, scene: &mut Scene, lines: &[FrameLine<\'_>], start: usize, end: usize, color: Color) {');
body=once(body,"        let (s_line, s_byte) = offset_line_col(&self.text, start);\n        let (e_line, e_byte) = offset_line_col(&self.text, end);","        let (s_line, s_byte) = frame_line_position(lines, start.min(self.text.len()));\n        let (e_line, e_byte) = frame_line_position(lines, end.min(self.text.len()));");
body=once(body,"            let line_text = self.text.split('\\n').nth(s_line).unwrap_or(\"\");","            let line_text = lines[s_line].text;");
body=once(body,"        for line in s_line..=e_line {\n            let line_text = self.text.split('\\n').nth(line).unwrap_or(\"\");","        for (line, row) in lines.iter().enumerate().take(e_line + 1).skip(s_line) {\n            let line_text = row.text;");
body=once(body,"        let lines: Vec<&str> = if self.text.is_empty() { vec![\"\"] } else { self.text.split('\\n').collect() };","        let lines = frame_lines(&self.text);");
body=body.replaceAll("self.render_abs_range_highlight(&mut world_scene,","self.render_abs_range_highlight(&mut world_scene, &lines,");
body=once(body,"        for (i, line) in lines.iter().enumerate() {","        for (i, row) in lines.iter().enumerate() {");
body=once(body,"                        let line_start = offset_at_line_col(&self.text, i, 0);\n                        let line_end = line_start + line.len();","                        let line_start = row.start;\n                        let line_end = line_start + row.text.len();");
body=once(body,"            self.render_colored_line(&mut world_scene, line, i, y);","            self.render_colored_line(&mut world_scene, row.text, row.start, y);");
body=once(body,"    fn render_colored_line(&self, scene: &mut Scene, line: &str, line_index: usize, y: f64) {\n        if line.is_empty() {\n            return;\n        }\n        let line_start = offset_at_line_col(&self.text, line_index, 0);","    fn render_colored_line(&self, scene: &mut Scene, line: &str, line_start: usize, y: f64) {\n        if line.is_empty() {\n            return;\n        }");
const addition=String.raw`
pub(super) struct FrameLine<'a> {
    pub(super) text: &'a str,
    pub(super) start: usize,
}

/// 🗂️ The text slices and starting byte offsets that a scene shares across its paint passes.
pub(super) fn frame_lines(text: &str) -> Vec<FrameLine<'_>> {
    text.split('\n').scan(0, |start, text| {
        let row = FrameLine { text, start: *start };
        *start += text.len() + 1;
        Some(row)
    }).collect()
}

/// 🎯️ The source line and byte column of an offset already clamped to the document.
pub(super) fn frame_line_position(lines: &[FrameLine<'_>], offset: usize) -> (usize, usize) {
    let line = lines.partition_point(|row| row.start <= offset) - 1;
    (line, offset - lines[line].start)
}

#[cfg(test)]
#[test]
fn editor_frame_line_index_matches_source_geometry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/frame-lines.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        let lines = frame_lines(text);
        assert_eq!(lines.iter().map(|line| line.start).collect::<Vec<_>>(), row["starts"].as_array().unwrap().iter().map(|start| start.as_u64().unwrap() as usize).collect::<Vec<_>>());
        for offset in 0..=text.len() {
            assert_eq!(frame_line_position(&lines, offset), offset_line_col(text, offset), "{offset}: {text:?}");
        }
    }
}
`;
const neutral=[
 {text:"",starts:[0]},
 {text:"a\n",starts:[0,2]},
 {text:"café\n🙂x\n",starts:[0,6,12]},
 {text:"\n\n雪\n",starts:[0,1,2,6]},
 {text:"a\r\nb",starts:[0,3]},
];
const independent=`import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./frame-lines.json";

test("frame line starts equal the newline byte offsets in the neutral fixture", () => {
 const db=new Database(":memory:");
 try {
  const oracle=db.query("with recursive bytes(at) as (select 1 union all select at+1 from bytes where at<length(?1)) select at as start from bytes where substr(?1,at,1)=x'0A' order by at");
  for(const row of fixture){
   const bytes=new TextEncoder().encode(row.text);
   expect([0,...(oracle.all(bytes) as {start:number}[]).map(line=>line.start)]).toEqual(row.starts);
  }
 }finally{db.close();}
});
`;
await mkdir(out);
try{
 for(const name of ["base","tree"])await cp(join(from,name),join(out,name),{recursive:true,errorOnExist:true,force:false});
 await writeFile(join(out,"tree",fixture),JSON.stringify(neutral,null,2)+"\n",{flag:"wx"});
 await writeFile(join(out,"tree",oracle),independent,{flag:"wx"});
 await writeFile(join(out,"tree",host),body);
 await writeFile(join(out,"tree",geometry),once(positions,"// #endregion 🔖️EditorState",addition+"// #endregion 🔖️EditorState"));
 const encoded=JSON.stringify(meta,null,2)+"\n";
 await writeFile(join(out,"stage.json"),encoded,{flag:"wx"});
 for(const name of await readdir(join(out,"tree"),{recursive:true}))assert(join(out,"tree",name).length<=256);
 console.log(JSON.stringify({stage:meta.id,digest:sha(Buffer.from(encoded))}));
}catch(error){await rm(out,{recursive:true,force:true});throw error;}
