import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
const path="🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/📄️raster-sources/🧪️tests/🔣️mounted-roster.json";
test("mounted roster JSON agrees with SQLite",()=>{const row=JSON.parse(readFileSync(path,"utf8"));using db=new Database(":memory:");const got=db.query("select json_extract(value,'$[0]') as id,json_extract(value,'$[1]') as uri from json_each(?1)").all(row.wire) as {id:string;uri:string}[];expect(got.map(value=>[value.id,value.uri])).toEqual(row.rows);expect(JSON.parse(row.replacement)).not.toEqual(row.rows);});
