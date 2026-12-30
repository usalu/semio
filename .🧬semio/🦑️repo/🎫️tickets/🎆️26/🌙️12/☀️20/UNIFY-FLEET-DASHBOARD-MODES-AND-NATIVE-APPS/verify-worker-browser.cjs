const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const root = path.join(__dirname, "../../../../../../..");
const consoleRoot = path.join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console");
const read = file => fs.readFileSync(path.join(consoleRoot, file), "utf8");
const html = read("index.html").replace(/\/\* ([a-z.]+\.(?:js|css)) \*\//g, (_, file) => read(file));
const now = Date.now();
const worker = {id:"build-worker",at:now,online:true,activityAtMs:now,activityPartial:true,activity:[
  {kind:"harness",tool:"codex",project:"app",taskId:"check-124",pid:102,source:"harness",atMs:now,startedAtMs:now-1200}
]};
const quiet = {id:"quiet-worker",at:now,online:true,activityAtMs:now,activity:[]};
const incomplete = {id:"incomplete-worker",at:now,online:true,activityAtMs:now,activityPartial:true,activity:[]};
const state = {nodes:[worker,quiet,incomplete],events:[],samples:[],servers:[],clients:[],projects:[]};
const codebase = {atMs:now,nodes:[{...worker,activityAtMs:now+1,activity:[
  {kind:"prompt",tool:"claude",taskId:"launch-123",project:"app",atMs:now,prompt:"private prompt text"}
]}],projects:[],builds:{runs:[],workers:[],health:[]},work:{tickets:[],goals:[],blockers:[]},dag:[]};
(async()=>{
  const browser=await chromium.launch({channel:"chrome"});
  try {
    const page=await browser.newPage({locale:"en",viewport:{width:1200,height:850}});
    const errors=[];
    page.on("pageerror",error=>errors.push(error.message));
    await page.route("https://fleet.test/**", route=>{
      const pathname=new URL(route.request().url()).pathname;
      if(pathname==="/api/state")return route.fulfill({json:state});
      if(pathname==="/api/codebase")return route.fulfill({json:codebase});
      if(pathname==="/api/series")return route.fulfill({json:{samples:[]}});
      if(pathname==="/")return route.fulfill({contentType:"text/html; charset=utf-8",body:html});
      return route.fulfill({status:404});
    });
    await page.goto("https://fleet.test/#token=fixture");
    const fleet=page.locator(".ovFleetWorkers");
    await fleet.getByText("check-124",{exact:true}).waitFor();
    await fleet.locator("[data-ov-telemetry]").selectOption("partial");
    assert.equal(await fleet.locator("tbody tr").count(),2);
    await fleet.locator('[data-ov-status]').selectOption("harness");
    assert.equal(await fleet.locator("tbody tr").count(),1);
    await fleet.locator('[data-ov-worker="build-worker"]').click();
    await fleet.locator(".ovDetail").getByText("102",{exact:true}).waitFor();
    await page.locator('#nav [data-view="codebase"]').click();
    const repo=page.locator(".ovBody");
    await repo.getByText("launch-123",{exact:true}).waitFor();
    assert.equal(await repo.getByText("check-124",{exact:true}).count(),0);
    await repo.locator('[data-ov-worker="build-worker"]').click();
    await repo.locator(".ovDetail").getByText("claude",{exact:true}).waitFor();
    assert.equal(await repo.getByText("private prompt text",{exact:true}).count(),0);
    assert.deepEqual(errors,[]);
    console.log("Worker overview browser passed");
  } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1;});
