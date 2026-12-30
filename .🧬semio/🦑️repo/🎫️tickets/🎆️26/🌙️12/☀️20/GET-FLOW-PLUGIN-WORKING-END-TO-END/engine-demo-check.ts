import {resolve,join} from "node:path";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import fixture from "./engine-demo.json" with {type:"json"};
const origin=process.argv[2];if(!origin)throw Error("loopback origin required");
const {chromium}=await import(resolve("node_modules/playwright/index.mjs"));
const browser=await chromium.launch({channel:"chrome"}),page=await browser.newPage(),errors:string[]=[];page.on("pageerror",error=>errors.push(String(error)));
const db=new Database(":memory:");
try{await page.goto(origin);await page.waitForFunction(()=>document.getElementById("status")?.textContent==="Ready",{timeout:30000});
const get=async(id:string)=>JSON.parse((await page.locator("#"+id).textContent())!);
await page.locator("#camera").click();let flow=await get("flow-output");assert.deepEqual(Object.keys(flow.snapshot).sort(),["camera","edges","nodes","schema"]);const expected=db.query("select (?1-200)/?2 as x, (?3-150)/?2 as y").get(240,fixture.camera.zoom,190) as {x:number;y:number};assert.ok(Math.abs((flow.worldAt[0]-flow.worldOrigin[0])-expected.x)<1e-8);assert.ok(Math.abs((flow.worldAt[1]-flow.worldOrigin[1])-expected.y)<1e-8);
const before=JSON.stringify(flow.snapshot);await page.locator("#roundtrip").click();flow=await get("flow-output");assert.equal(JSON.stringify(flow.snapshot),before);
await page.locator("#select").click();const graph=await get("graph-output");const expectedNodes=(db.query("select json_group_array(id) as ids from (select json_extract(value, '$.id') as id from json_each(?1) order by id)").get(JSON.stringify(fixture.scene.nodes)) as {ids:string}).ids;assert.deepEqual(graph.selected.sort(),JSON.parse(expectedNodes));
await page.locator("#replace-all").click();const editor=await get("editor-output");const expectedText=(db.query("select replace(?1,?1,?2) as text").get(fixture.initialText,fixture.replacement) as {text:string}).text;assert.equal(editor.text,expectedText);assert.deepEqual(errors,[]);await page.screenshot({path:join(import.meta.dir,"🗑️generated","engine-demo.png"),fullPage:true});console.log(JSON.stringify({chrome:browser.version(),graph:graph.selected,editor:editor.text,snapshot:Object.keys(flow.snapshot),worldAt:flow.worldAt,errors}));
}finally{db.close();await browser.close()}
