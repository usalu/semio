import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {JSDOM} from "jsdom";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms";
test("image fixture is valid SVG across the native resource bounds",()=>{
 const fixture=JSON.parse(readFileSync(resolve(root,"🧪️tests/🧫️fixtures/🖼️resource.json"),"utf8"));
 const native=readFileSync("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs","utf8");
 const limits=readFileSync(resolve(root,"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📂️import-form/🧭plan/🦀️.rs"),"utf8");
 expect(native).toContain("WINDOW_RESOURCE_PAGE_BYTES: usize = 128 * 1024");expect(native).toContain("WINDOW_RESOURCE_MAX_BYTES: usize = 4 * 1024 * 1024");expect(limits).toContain("IMPORT_FILE_MAXIMUM_BYTES: usize = 8 * 1024 * 1024");
 const db=new Database(":memory:");try {
 for(const [kind,count] of [["paged",fixture.repeat],["oversized",fixture.oversized.repeat]] as const){
  const uri=fixture.prefix+"x".repeat(count)+fixture.suffix;expect(uri.startsWith("data:image/svg+xml,")).toBe(true);
  const bytes=Buffer.byteLength(uri); const backup=JSON.stringify({schema:"forms.form",id:"oversized-image-choice",version:"1",title:"Large image choice",definition:{steps:[{id:"gallery-page",title:"Large image choice",blocks:[{id:"gallery",kind:"multi",appearance:"images",label:"Large image choice",options:[{value:"blue",label:"Blue square",src:uri}]}]}]},responses:[],structure:{},results:{}}); expect(Buffer.byteLength(backup)).toBeLessThan(8*1024*1024);const row=db.query("SELECT ? > ? AS pastPage, ? <= ? AS underResource, ? < ? AS underImport").get(bytes,128*1024,bytes,4*1024*1024,bytes,8*1024*1024) as {pastPage:number,underResource:number,underImport:number};
  expect(row.pastPage).toBe(1);expect(row.underResource).toBe(kind==="paged"?1:0);expect(row.underImport).toBe(1);
  const xml=decodeURIComponent(uri.slice("data:image/svg+xml,".length));const svg=new JSDOM(xml,{contentType:"image/svg+xml"});expect(svg.window.document.documentElement.localName).toBe("svg");expect(svg.window.document.querySelector("rect")?.getAttribute("fill")).toBe("blue");svg.window.close();
 }
 const render=readFileSync(resolve(root,"🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🖼️render/🦀️.rs"),"utf8");expect(render).toContain(fixture.oversized.en);expect(render).toContain(fixture.oversized.de);
 }finally{db.close();}
});
