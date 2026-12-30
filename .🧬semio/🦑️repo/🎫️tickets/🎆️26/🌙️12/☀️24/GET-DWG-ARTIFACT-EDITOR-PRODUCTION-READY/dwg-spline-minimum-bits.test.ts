import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-spline-minimum-bits.json" with {type:"json"};
test("spline counts must fit the remaining main stream before allocation",async()=>{
 const sql=new Database(":memory:");
 const oracle=sql.query("select (2 * ?1 + (6 + 2 * ?3) * ?2) <= ?4 as admitted");
 for(const row of fixture) expect(Boolean((oracle.get(row.knots,row.points,Number(row.weighted),row.available) as any).admitted)).toBe(row.admit);
 const p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/🧱️records/📐️entities/🦀️.rs";
 const s=await Bun.file(p).text(),start=s.indexOf("DWG_TYPE_SPLINE => {",s.indexOf("pub fn begin_entity_body")),end=s.indexOf("DWG_TYPE_FACE3D => {",start),body=s.slice(start,end);
 expect(start).toBeGreaterThan(-1);
 expect(body.indexOf("minimum_spline_bits")).toBeGreaterThan(-1);
 expect(body.indexOf("minimum_spline_bits")).toBeLessThan(body.indexOf("let knots ="));
 expect(body).toContain("frame.main_end_bit.checked_sub(data.bit_position())");
});
