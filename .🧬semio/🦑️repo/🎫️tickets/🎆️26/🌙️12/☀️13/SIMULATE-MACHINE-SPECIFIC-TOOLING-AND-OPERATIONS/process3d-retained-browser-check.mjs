import assert from "node:assert/strict";
import { chromium } from "playwright";
const endpoint = new URL(process.argv[2]);
assert.equal(endpoint.hostname, "127.0.0.1");
const browser = await chromium.launch({headless:true}).catch(error => {
  if (!String(error).includes("Executable doesn't exist")) throw error;
  return chromium.launch({channel:"chrome",headless:true});
});
try {
  const page = await browser.newPage({viewport:{width:1440,height:900}});
  const events=[];
  page.on("pageerror",error=>events.push(["pageerror",error.message.slice(0,1200)]));
  page.on("console",line=> {
    if (line.type()==="error" || /process3d|demo|extension/i.test(line.text())) events.push([line.type(),line.text().slice(0,1000)]);
  });
  page.on("response",response=> {
    if (response.status()>=400 && new URL(response.url()).hostname==="127.0.0.1") events.push([response.status(),new URL(response.url()).pathname]);
  });
  await page.goto(endpoint.toString());
  await page.getByRole("button",{name:"Workshop",exact:true}).waitFor({timeout:30000});
  const progress = page.getByText("Opening example Demo", {exact:false}).first();
  await progress.waitFor({state:"hidden",timeout:180000});
  await page.getByText("No example",{exact:true}).first().waitFor({state:"hidden",timeout:240000});
  await page.getByRole("button",{name:"Workshop",exact:true}).click({timeout:30000});
  const names = ["Circular Saw", "Band Saw", "CNC Router", "Generic Saw", "Place Member", "Resistance Spot Welder"];
  const matches = [];
  for (const name of names) if (await page.getByText(name,{exact:true}).count()) matches.push(name);
  console.log(JSON.stringify({matches, body:(await page.locator("body").innerText()).slice(0,3200), status:page.url()}));
  console.log(JSON.stringify({events:events.slice(-40)}));
  assert(matches.includes("Circular Saw") && matches.includes("Band Saw"));
  const geometry=page.locator("canvas[data-world-geometry-drawn]:visible").first();
  await geometry.waitFor({timeout:30000});
  const drawn=await geometry.getAttribute("data-world-geometry-drawn");
  assert(drawn?.length>0, "native workpiece geometry was drawn");
  const routed = await page.getByText("CNC Router — Routed Pass",{exact:true}).count();
  const pocket = await page.getByText("CNC Router — Pocket",{exact:true}).count();
  const plunge=await page.getByText("Circular Saw — Plunge Groove",{exact:true}).count();
  if (process.env.PROCESS3D_REQUIRE_PLUNGE === "1") {
    assert(plunge > 0, "fresh workshop exposes the circular plunge groove");
  }
  if (process.env.PROCESS3D_REQUIRE_ROUTED === "1") {
    assert(routed > 0, "fresh workshop exposes the routed pass");
    assert.equal(pocket, 0, "the old generic pocket row is absent");
  }
  console.log(JSON.stringify({workshop:matches,canvas:true,drawn,routed,pocket,plunge}));
} finally { await browser.close(); }
