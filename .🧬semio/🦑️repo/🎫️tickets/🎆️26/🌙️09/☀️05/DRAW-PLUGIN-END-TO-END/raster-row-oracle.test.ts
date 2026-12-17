import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
test("row identity vectors match SQLite",()=>{const cases=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/row-identity.json","utf8"));using db=new Database(":memory:");const q=db.query("select (?1='same' and ?8='same' and ?2=7 and ?3=2 and ?4=0 and ?5=4 and length(?6)=4 and length(?7)=5 and substr(?6,1,3)='hos') as same");for(const row of cases){const result=q.get(row.issuer,row.generation,row.index,row.start,row.end,row.host,row.layer,row.source) as {same:number};expect(Boolean(result.same),row.name).toBe(row.same);}});
