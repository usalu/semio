import assert from "node:assert/strict";
import { chromium } from "playwright";
const endpoint = new URL(process.argv[2]);
assert.equal(endpoint.hostname,"127.0.0.1");
const browser=await chromium.launch({headless:true}).catch(error=>{
    if(!String(error).includes("Executable doesn't exist"))throw error;
    return chromium.launch({channel:"chrome",headless:true});
});
try {
    const page=await browser.newPage({viewport:{width:1500,height:950}});
    const faults=[];
    page.on("pageerror",error=>faults.push(error.message));
    await page.goto(endpoint.toString());
    const workshop=page.getByRole("button",{name:"Workshop",exact:true});
    await workshop.waitFor({timeout:30000});
    await page.getByText("Opening example Demo",{exact:false}).first().waitFor({state:"hidden",timeout:180000});
    await page.getByText("No example",{exact:true}).first().waitFor({state:"hidden",timeout:240000});
    const canvas=page.locator("canvas[data-world-geometry-drawn]:visible").first();
    await canvas.waitFor({timeout:30000});
    await workshop.click();
    await page.getByRole("button",{name:"Concrete",exact:true}).click();
    const machines=[["Wall Saw",/Wall Saw\s*—\s*Wall Cut/u],["Wall Chaser",/Wall Chaser\s*—\s*Chase/u]];
    if(process.env.PROCESS3D_REQUIRE_DIAMOND==="1") machines.push(["Diamond Saw",/Diamond Saw\s*—\s*Crosscut/u]);
    for(const [label,capability] of machines){
        const row=page.getByText(label,{exact:true}).first();
        await row.waitFor({timeout:25000});
        await row.click();
        await page.getByText(capability).first().waitFor({timeout:25000});
    }
    assert.deepEqual(faults,[]);
    console.log(JSON.stringify({installed:machines.map(([name])=>name),drawn:await canvas.getAttribute("data-world-geometry-drawn"),faults}));
} finally {
    await browser.close();
}
