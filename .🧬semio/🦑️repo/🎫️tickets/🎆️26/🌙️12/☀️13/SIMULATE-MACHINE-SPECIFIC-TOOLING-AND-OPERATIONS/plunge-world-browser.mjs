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
    await page.getByRole("button", {name: "Workshop", exact: true}).waitFor({timeout: 30000});
    await page.getByText("Opening example Demo", {exact: false}).first().waitFor({state: "hidden", timeout: 180000});
    await page.getByText("No example", {exact: true}).first().waitFor({state: "hidden", timeout: 240000});

    await page.getByRole("button", {name: "Catalogue", exact: true}).click();
    await page.getByRole("button", {name: "Stock", exact: true}).click();
    await page.getByRole("button", {name: "Timber Blank", exact: true}).click();
    const available = page.getByRole("button", {name: /Circular Saw — Plunge Groove/}).and(page.locator("button:enabled"));
    await available.click({timeout: 30000});
    const first = page.getByText("Circular Saw · Plunge Groove · Choose the groove start on the timber face", {exact: true});
    const second = page.getByText("Circular Saw · Plunge Groove · Choose the groove end on the same face", {exact: true});
    await first.waitFor({timeout: 15000});

    const canvas = page.locator('[data-surface-id="window:process-workpiece"] canvas[data-world-geometry-drawn]:visible').first();
    await canvas.waitFor({timeout: 30000});
    const old = await canvas.getAttribute("data-world-geometry-drawn");
    const viewport = await canvas.boundingBox();
    assert(viewport);
    async function pointAt(x, y) {
        const point = [viewport.x + x * viewport.width, viewport.y + y * viewport.height];
        const ownsPointer = await canvas.evaluate((surface, [x, y]) => {
            const target = document.elementFromPoint(x, y);
            return Boolean(target?.contains(surface) && target.closest('[data-surface-id="window:process-workpiece"]'));
        }, point);
        return ownsPointer ? point : undefined;
    }
    const grid = [0.5, 0.47, 0.53, 0.44, 0.56, 0.41, 0.59, 0.38, 0.62, 0.35, 0.65];
    let choice;
    for (const y of grid) {
        for (const x of grid) {
            const point = await pointAt(x, y);
            if (!point) continue;
            await page.mouse.click(...point);
            if (await second.waitFor({state: "visible", timeout: 140}).then(() => true, () => false)) {
                choice = [x, y, point];
                break;
            }
        }
        if (choice) break;
    }
    assert(choice, "a rendered timber point advanced the actual placement");
    await page.mouse.click(...choice[2]);
    assert(await second.isVisible(), "repeating the start did not publish an invalid zero-length groove");
    assert.equal(await canvas.getAttribute("data-world-geometry-drawn"), old);

    let finish;
    const offsets = [0.025, -0.025, 0.045, -0.045, 0.065, -0.065, 0.085, -0.085];
    for (const dx of offsets) {
        for (const dy of [0, ...offsets]) {
            const point = await pointAt(choice[0] + dx, choice[1] + dy);
            if (!point) continue;
            await page.mouse.move(...point);
            await page.mouse.click(...point);
            if (await second.waitFor({state: "hidden", timeout: 180}).then(() => true, () => false)) {
                finish = point;
                break;
            }
        }
        if (finish) break;
    }
    assert(finish, "a second admitted point committed the groove");
    await page.waitForFunction(({selector, before}) => {
        const drawn = document.querySelector(selector)?.getAttribute("data-world-geometry-drawn");
        return Boolean(drawn && drawn !== before);
    }, {selector: '[data-surface-id="window:process-workpiece"] canvas[data-world-geometry-drawn]', before: old}, {timeout: 60000});
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({start: choice[2], finish, before: old, after: await canvas.getAttribute("data-world-geometry-drawn")}));
} finally {
    await browser.close();
}

