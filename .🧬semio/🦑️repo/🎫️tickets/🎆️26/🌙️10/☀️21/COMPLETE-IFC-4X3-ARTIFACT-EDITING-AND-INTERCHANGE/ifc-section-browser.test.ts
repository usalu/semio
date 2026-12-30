import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcTexturePreviewFixture } from "./ifc-texture-preview-fixture.ts";
import textureVector from "./ifc-texture-preview.json";
const manyWalls = async () => { const source = await readFile(resolve(directory, "wall.ifc"), "utf8"), records = []; for (let i = 0; i < 1400; i++) {
    const guid = "0" + i.toString(36).padStart(21, "0");
    records.push(`#${1000 + i}=IFCWALL('${guid}',$,'Repeated wall',$,$,#9,#15,$,.NOTDEFINED.);`);
} const tail = source.lastIndexOf("ENDSEC;"); return Buffer.from(source.slice(0, tail) + records.join("\n") + "\n" + source.slice(tail)); };
const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype")), { serveStaticSite, closeStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("front section keeps each measured wall half, picks visible faces, and leaves export unchanged", async () => { const { server, origin } = await serveStaticSite(directory), browser = await chromium.launch(); try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1280, height: 900 } }), errors: string[] = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    await page.locator("#entity option[value=\"16\"]").waitFor({ state: "attached" });
    await page.locator("#view-direction").selectOption("front");
    const section = page.locator("#section-enabled");
    await section.waitFor({ state: "visible", timeout: 4000 });
    expect(await page.locator("#section-offset").getAttribute("min")).toBe("-2");
    expect(await page.locator("#section-offset").getAttribute("max")).toBe("2");
    const original = await readFile(resolve(directory, "wall.ifc"));
    const sample = async () => page.locator("#view").evaluate((canvas: HTMLCanvasElement) => { const scale = Math.min(canvas.width, canvas.height) * .35, ctx = canvas.getContext("2d")!; return [-1, 1].map(x => ctx.getImageData(Math.round(canvas.width / 2 + x / 2 * scale), Math.round(canvas.height / 2), 1, 1).data[3]); });
    const settle = () => page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    await section.check();
    await page.locator("#section-offset").fill("0");
    await page.locator("#section-side").selectOption("positive");
    await settle();
    expect(await sample()).toEqual([0, 255]);
    const canvas = page.locator("#view"), box = await canvas.boundingBox();
    expect(box).not.toBeNull();
    const clickWorld = async (x: number) => { const point = await canvas.evaluate((surface: HTMLCanvasElement, x) => { const box = surface.getBoundingClientRect(), scale = Math.min(surface.width, surface.height) * .35, px = surface.width / 2 + x / 2 * scale; return { x: box.left + surface.clientLeft + px * surface.clientWidth / surface.width, y: box.top + surface.clientTop + surface.height / 2 * surface.clientHeight / surface.height }; }, x); await page.mouse.click(point.x, point.y); };
    await page.locator("#entity").selectOption("8");
    await clickWorld(-1);
    expect(await page.locator("#entity").inputValue()).toBe("8");
    await clickWorld(1);
    await page.waitForFunction(() => document.querySelector<HTMLSelectElement>("#entity")?.value === "16");
    await page.locator("#entity").selectOption("8");
    const immediate = await page.evaluate(() => { const side = document.querySelector<HTMLSelectElement>("#section-side")!, offset = document.querySelector<HTMLInputElement>("#section-offset")!, canvas = document.querySelector<HTMLCanvasElement>("#view")!, box = canvas.getBoundingClientRect(), scale = Math.min(canvas.width, canvas.height) * .35, x = box.left + canvas.clientLeft + (canvas.width / 2 + .5 * scale) * canvas.clientWidth / canvas.width, y = box.top + canvas.clientTop + canvas.height / 2 * canvas.clientHeight / canvas.height; side.value = "negative"; side.dispatchEvent(new Event("change", { bubbles: true })); offset.value = "0.25"; offset.dispatchEvent(new Event("input", { bubbles: true })); offset.value = "0"; offset.dispatchEvent(new Event("input", { bubbles: true })); canvas.setPointerCapture = () => { }; canvas.dispatchEvent(new PointerEvent("pointerdown", { pointerId: 1, button: 0, clientX: x, clientY: y, bubbles: true })); canvas.dispatchEvent(new PointerEvent("pointerup", { pointerId: 1, button: 0, clientX: x, clientY: y, bubbles: true })); return document.querySelector<HTMLSelectElement>("#entity")!.value; });
    expect(immediate).toBe("8");
    await settle();
    expect(await sample()).toEqual([255, 0]);
    await clickWorld(1);
    expect(await page.locator("#entity").inputValue()).toBe("8");
    await clickWorld(-1);
    await page.waitForFunction(() => document.querySelector<HTMLSelectElement>("#entity")?.value === "16");
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(original);
    await page.locator("#file").setInputFiles({ name: "wall-reopen.ifc", mimeType: "application/x-ifc", buffer: original });
    await page.waitForFunction(() => !document.querySelector<HTMLInputElement>("#section-enabled")?.checked);
    expect(await section.isChecked()).toBe(false);
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-geometry").click();
    await page.locator("#extrusion-depth").waitFor({ state: "visible" });
    await section.check();
    await page.locator("#extrusion-depth").fill("2.5");
    await page.locator("#extrusion-apply").click();
    await page.waitForFunction(() => !document.querySelector<HTMLInputElement>("#section-enabled")?.checked);
    expect(await section.isChecked()).toBe(false);
    await page.locator("#language").selectOption("de");
    expect(await page.locator("#section-label").textContent()).toContain("Schnitt");
    expect(errors).toEqual([]);
}
finally {
    await browser.close();
    await closeStaticSite(server);
} }, 120000);
test("clipped placed IFC texture retains source corner colors", async () => { const { server, origin } = await serveStaticSite(directory), browser = await chromium.launch(); try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "texture.ifc", mimeType: "application/x-ifc", buffer: await makeIfcTexturePreviewFixture({ placed: true }) });
    await page.locator("#entity option[value=\"1001\"]").waitFor({ state: "attached" });
    await page.locator("#section-enabled").check();
    await page.locator("#section-offset").fill("0");
    await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    const result = await page.locator("#view").evaluate((canvas: HTMLCanvasElement, points) => { const scale = Math.min(canvas.width, canvas.height) * .35, cos = Math.cos(.7), sin = Math.sin(.7), pitch = Math.sin(.5), ctx = canvas.getContext("2d")!; return points.map(([x, y]) => { const px = Math.round(canvas.width / 2 + (cos * x - sin * y) * scale), py = Math.round(canvas.height / 2 + pitch * (sin * x + cos * y) * scale); return [...ctx.getImageData(px, py, 1, 1).data]; }); }, textureVector.expectedPixels.map(pixel => pixel.xy));
    expect(result[0]![3]).toBe(0);
    expect(result[2]![3]).toBe(0);
    expect(result[1]).toEqual(textureVector.expectedPixels[1]!.rgba);
    expect(result[3]).toEqual(textureVector.expectedPixels[3]!.rgba);
}
finally {
    await browser.close();
    await closeStaticSite(server);
} }, 120000);
test("rapid section changes supersede an in-flight same-view frame", async () => { const { server, origin } = await serveStaticSite(directory), browser = await chromium.launch(); try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    await page.addInitScript(() => { const fills = new WeakMap<object, number>(), publications: number[] = [], context = CanvasRenderingContext2D.prototype, fill = context.fill, draw = context.drawImage; Object.assign(window, { sectionPublications: publications }); context.fill = function (...args: Parameters<typeof fill>) { fills.set(this.canvas, (fills.get(this.canvas) ?? 0) + 1); return fill.apply(this, args); }; context.drawImage = function (...args: Parameters<typeof draw>) { if (this.canvas.id === "view")
        publications.push(fills.get(args[0]) ?? 0); return Reflect.apply(draw, this, args) as void; }; });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "large.ifc", mimeType: "application/x-ifc", buffer: await manyWalls() });
    await page.waitForFunction(() => /^(Ready|Could not complete)/.test(document.querySelector("#status")?.textContent ?? ""), undefined, { timeout: 90000 });
    expect(await page.locator("#status").textContent()).toStartWith("Ready");
    await page.locator("#frame-progress").waitFor({ state: "hidden", timeout: 90000 });
    await page.locator("#section-enabled").check();
    await page.locator("#frame-progress").waitFor({ state: "visible", timeout: 15000 });
    const start = await page.evaluate(() => { const seen = (window as any).sectionPublications as number[], offset = document.querySelector<HTMLInputElement>("#section-offset")!; const count = seen.length; offset.value = offset.min; offset.dispatchEvent(new Event("input", { bubbles: true })); offset.value = offset.max; offset.dispatchEvent(new Event("input", { bubbles: true })); return count; });
    await page.waitForFunction(count => (window as any).sectionPublications.length > count,start,{timeout:90000});
    await page.locator("#frame-progress").waitFor({ state: "hidden", timeout: 90000 });
    const publications = await page.evaluate(start => (window as any).sectionPublications.slice(start), start);
    expect(publications).toHaveLength(1);
    expect(publications[0]).toBeLessThan(10000);
}
finally {
    await browser.close();
    await closeStaticSite(server);
} }, 180000);
