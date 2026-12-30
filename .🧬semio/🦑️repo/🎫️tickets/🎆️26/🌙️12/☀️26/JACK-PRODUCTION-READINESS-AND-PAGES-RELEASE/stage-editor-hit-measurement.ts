import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cp, lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"), from=join(generated,"ma"), out=join(generated,"md");
const canvas="🧰️framework/🔨️modules/🖼️canvas", editor="🧰️framework/🔨️modules/✍️editor";
const text=canvas+"/🎬️scene/🏷️text/🦀️.rs",geometry=editor+"/🔤️text-geometry/🦀️.rs";
const fixture=canvas+"/🧪️tests/label-hit.json",oracle=canvas+"/🧪️tests/label-hit.test.ts";
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const metaBytes=await readFile(join(from,"stage.json"));
assert.equal(sha(metaBytes),"3f73ddf2c8f6e527f144f12e643c6f8271cec567e43415b56d1a88692ba48410");
const meta=JSON.parse(metaBytes.toString("utf8"));
meta.id="md";
meta.title="Reuse Canvas line measurement across exact editor pointer hit boundaries";
const oldText=await readFile(join(from,"tree",text),"utf8"), oldGeometry=await readFile(join(from,"tree",geometry),"utf8");
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
const same=(text,begin,end)=>{const a=text.indexOf(begin),b=text.indexOf(end,a+begin.length);assert(a>=0&&b>a);return text.slice(a,b);};
const begin='pub fn label_byte_world_x(line: &str, byte_offset: usize, origin_x: f64, px: f64) -> f64 {';
const finish="/// ⇥️ The leading whitespace";
const measurement=String.raw`pub fn label_byte_world_x(line: &str, byte_offset: usize, origin_x: f64, px: f64) -> f64 {
    label_line_measurement(line, origin_x, px)(byte_offset)
}

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
fn label_line_measurement(line: &str, origin_x: f64, px: f64) -> impl Fn(usize) -> f64 + '_ {
    let (indent, width) = line_indent(line, px);
    let inked = &line[indent..];
    let layout = std::cell::OnceCell::new();
    move |offset| {
        let offset = label_byte_boundary(line, offset);
        if offset <= indent {
            return origin_x + line_indent(&line[..offset], px).1;
        }
        let Some(layout) = *layout.get_or_init(|| label_line_layout(inked, px)) else {
            return origin_x + width;
        };
        let advance = label_prefix_advance_svg(inked, offset - indent, px);
        origin_x + width + (layout.pad + advance - layout.bx) * layout.scale
    }
}

`;
const position=String.raw`/// 🎯️ The exact byte boundary selected between adjacent measured positions in one painted line.
pub fn label_hit_byte(line: &str, world_x: f64, origin_x: f64, px: f64) -> usize {
    #[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
    let measure = label_line_measurement(line, origin_x, px);
    #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
    let measure = |offset| label_byte_world_x(line, offset, origin_x, px);
    byte_at_measured_midpoints(line, world_x, measure)
}

fn byte_at_measured_midpoints(line: &str, world_x: f64, measure: impl Fn(usize) -> f64) -> usize {
    if line.is_empty() {
        return 0;
    }
    let mut left = measure(0);
    let mut start = 0;
    for end in line.char_indices().skip(1).map(|(offset, _)| offset).chain(std::iter::once(line.len())) {
        let right = measure(end);
        if world_x < (left + right) * 0.5 {
            return start;
        }
        start = end;
        left = right;
    }
    line.len()
}

#[cfg(test)]
#[test]
fn label_hit_uses_exact_utf8_boundaries_and_first_crossing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/label-hit.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        let line = row["line"].as_str().unwrap();
        let positions = row["positions"].as_array().unwrap();
        let offsets = line.char_indices().map(|(offset, _)| offset).chain(std::iter::once(line.len())).collect::<Vec<_>>();
        let count = std::cell::Cell::new(0);
        let landed = byte_at_measured_midpoints(line, row["x"].as_f64().unwrap(), |offset| {
            assert_eq!(offsets[count.get()], offset);
            let value = positions[count.get()].as_f64().unwrap();
            count.set(count.get() + 1);
            value
        });
        assert_eq!(landed, row["byte"].as_u64().unwrap() as usize, "{row}");
        assert_eq!(count.get(), row["measurements"].as_u64().unwrap() as usize, "{row}");
    }
}

`;
let next=once(oldText,same(oldText,begin,finish),measurement);
const world="/// 🌎️ World x range for a byte span in a code line.";
next=once(next,world,position+world);
const nextGeometry=once(oldGeometry,same(oldGeometry,"pub(super) fn hit_byte_in_line","pub(super) fn offset_line_col"),"pub(super) fn hit_byte_in_line(line: &str, world_x: f64, line_origin_x: f64, font_px: f64) -> usize {\n    canvas_text::label_hit_byte(line, world_x, line_origin_x, font_px)\n}\n\n");
const neutral=[
 {line:"",positions:[0],x:20,byte:0,measurements:0},
 {line:"é🙂z",positions:[0,8,18,24],x:4,byte:2,measurements:3},
 {line:"é🙂z",positions:[0,8,18,24],x:21,byte:7,measurements:4},
 {line:"affi",positions:[0,10,7,9,20],x:6,byte:1,measurements:3},
 {line:"a雪",positions:[2,7,19],x:-5,byte:0,measurements:2},
 {line:"a雪",positions:[2,7,19],x:200,byte:4,measurements:3},
];
const independent=`import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./label-hit.json";

test("the first midpoint crossing preserves UTF-8 byte positions", () => {
 const db=new Database(":memory:");
 try {
  const oracle=db.query("with adjacent as (select key,value,lead(value) over(order by key) as following from json_each(?1)) select key from adjacent where following is not null and ?2 < (value+following)*0.5 order by key limit 1");
  for(const row of fixture){
   const lengths=[...row.line].map(scalar=>new TextEncoder().encode(scalar).length);
   const match=oracle.get(JSON.stringify(row.positions),row.x) as {key:number}|null;
   const index=match?.key??lengths.length;
   expect(lengths.slice(0,index).reduce((a,b)=>a+b,0)).toEqual(row.byte);
   expect(row.line.length===0?0:Math.min(index+2,row.positions.length)).toEqual(row.measurements);
  }
 }finally{db.close();}
});
`;
for(const path of [fixture,oracle])await assert.rejects(lstat(path),{code:"ENOENT"});
await mkdir(out);
try{
 for(const name of ["base","tree"])await cp(join(from,name),join(out,name),{recursive:true,errorOnExist:true,force:false});
 await writeFile(join(out,"tree",fixture),JSON.stringify(neutral,null,2)+"\n",{flag:"wx"});
 await writeFile(join(out,"tree",oracle),independent,{flag:"wx"});
 await writeFile(join(out,"tree",text),next);
 await writeFile(join(out,"tree",geometry),nextGeometry);
 const encoded=JSON.stringify(meta,null,2)+"\n";
 await writeFile(join(out,"stage.json"),encoded,{flag:"wx"});
 for(const name of await readdir(join(out,"tree"),{recursive:true}))assert(join(out,"tree",name).length<=256);
 console.log(JSON.stringify({stage:meta.id,digest:sha(Buffer.from(encoded))}));
}catch(error){await rm(out,{recursive:true,force:true});throw error;}
