import sharp from "sharp";
import {SaxesParser} from "saxes";
import {strict as assert} from "node:assert";
const rgba=Buffer.from([220,40,90,255,10,180,60,255,50,80,240,255,240,210,20,255]);
const png=await sharp(rgba,{raw:{width:2,height:2,channels:4}}).png().toBuffer();
const uri="data:image/png;base64,"+png.toString("base64");
const fixture={schema:"semio.draw.svg.embedded-png-contract.v1",width:2,height:2,rgba:[...rgba],cases:[
{name:"href",attribute:"href",uri,accepted:true},
{name:"xlink",attribute:"xlink:href",uri,accepted:true},
{name:"external",attribute:"href",uri:"https://example.invalid/a.png",accepted:false},
{name:"malformed",attribute:"href",uri:"data:image/png;base64,%%%",accepted:false}
]};
await Bun.write(new URL("./draw-svg-embedded-png-fixture.json",import.meta.url),JSON.stringify(fixture,null,2)+"\n");
for(const row of fixture.cases.filter(x=>x.accepted)){
 const xml='<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="2" height="2"><image x="0" y="0" width="2" height="2" preserveAspectRatio="none" '+row.attribute+'="'+row.uri+'"/></svg>';
 let attribute;const parser=new SaxesParser({xmlns:true});parser.on("opentag",tag=>{if(tag.local==="image")attribute=Object.values(tag.attributes).find(a=>a.local==="href");});parser.write(xml).close();
 assert.equal(attribute.value,uri);assert.equal(attribute.uri,row.attribute==="href"?"":"http://www.w3.org/1999/xlink");
 const rendered=await sharp(Buffer.from(xml)).ensureAlpha().raw().toBuffer();assert.deepEqual(rendered,rgba);
}
console.log("saxes namespace and sharp PNG/SVG pixels agree for href and XLink");
