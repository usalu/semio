import assert from "node:assert/strict";
import { chromium } from "playwright";

const endpoint = new URL(process.argv[2]);
assert.equal(endpoint.hostname, "127.0.0.1");
const browser = await chromium.launch({headless: true}).catch(error => {
    if (!String(error).includes("Executable doesn't exist")) throw error;
    return chromium.launch({channel: "chrome", headless: true});
});
try {
    const page = await browser.newPage({viewport: {width: 1440, height: 900}});
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(endpoint.toString());
    const workshop = page.getByRole("button", {name: "Workshop", exact: true});
    await workshop.waitFor({timeout: 30000});
    await page.getByText("Opening example Demo", {exact: false}).first().waitFor({state: "hidden", timeout: 180000});
    await page.getByText("No example", {exact: true}).first().waitFor({state: "hidden", timeout: 240000});
    await workshop.click();
    await page.getByText("Circular Saw", {exact: true}).first().waitFor({timeout: 30000});
    const geometry = page.locator("canvas[data-world-geometry-drawn]:visible").first();
    await geometry.waitFor({timeout: 30000});
    const wood = page.getByRole("button", {name: "Wood", exact: true});
    await wood.waitFor({timeout: 15000});
    const machines = [
        ["Miter Saw", /Miter Saw\s*—\s*Miter Cut/i],
        ["Thicknesser", /Thicknesser\s*—\s*Plane to Thickness/i],
        ["Jointer", /Jointer\s*—\s*Joint Face/i],
        ["Biscuit Joiner", /Biscuit Joiner\s*—\s*Biscuit Slot/i],
        ["Nail Gun", /Nail Gun\s*—\s*Drive Nail/i],
    ];
    await wood.click();
    for (const [label, capability] of machines) {
        const row = page.getByText(label, {exact: true}).first();
        await row.waitFor({timeout: 20000});
        await row.click();
        await page.getByText(capability).first().waitFor({timeout: 20000});
    }
    await page.keyboard.press("Escape");
    const hit = await geometry.evaluate(canvas => {
        const rect=canvas.getBoundingClientRect();
        const points=[0.5,0.35,0.65,0.25,0.75].flatMap(x=>[0.5,0.4,0.6,0.3,0.7].map(y=>[rect.x+rect.width*x,rect.y+rect.height*y]));
        return points.map(([x,y])=>{const el=document.elementFromPoint(x,y);return {x,y,hit:!!el&&(el===canvas||(el.contains(canvas)&&!!el.closest('[data-surface-id="window:process-workpiece"]')))};}).find(p=>p.hit);
    });
    assert(hit,"visible workpiece must expose a pointer target");
    await page.mouse.click(hit.x,hit.y,{button:"right"});
    await page.getByText("Nail Gun",{exact:true}).last().hover({timeout:10000});
    await page.getByText("Drive Nail",{exact:true}).last().click({timeout:10000});
    const guidance=page.getByText("confirm backing, fixtures and trigger",{exact:false});
    await guidance.waitFor({timeout:15000});
    await page.keyboard.press("Escape");
    await guidance.waitFor({state:"hidden",timeout:10000});
    assert.equal(errors.length, 0, errors.join("\n"));
    console.log(JSON.stringify({installed: machines.map(([name]) => name), drawn: await geometry.getAttribute("data-world-geometry-drawn"), errors}));
} finally { await browser.close(); }
