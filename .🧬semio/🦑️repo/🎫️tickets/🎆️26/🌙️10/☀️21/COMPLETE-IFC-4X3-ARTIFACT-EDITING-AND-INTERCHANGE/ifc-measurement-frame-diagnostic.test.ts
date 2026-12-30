import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { Box3, Vector3 } from "three";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-measurement.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("diagnoses native viewport measurement frames and pointer delivery", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
    const failures: string[] = [];
    page.on("pageerror",error=>failures.push(String(error)));
    const state=()=>page.evaluate(()=>{
      const view=document.querySelector<HTMLCanvasElement>("#view")!,box=view.getBoundingClientRect();
      return {measure:document.querySelector("#measure-status")?.textContent,pending:!document.querySelector<HTMLElement>("#frame-controls")?.hidden,
        png:!document.querySelector<HTMLButtonElement>("#download-preview")?.disabled,
        box:[box.left,box.top,box.width,box.height],layout:[view.clientWidth,view.clientHeight],buffer:[view.width,view.height],
        scroll:[scrollX,scrollY],viewport:[innerWidth,innerHeight],active:document.activeElement?.id,
        hits:(window as Window&{measurementHits?: unknown[]}).measurementHits};
    });
    await page.addInitScript(()=>{
      const w=window as Window&{measurementHits?: unknown[]};
      w.measurementHits=[];
      for(const type of ["pointerdown","pointerup"]) document.addEventListener(type,event=>{
        const pointer=event as PointerEvent;
        w.measurementHits!.push([type,pointer.clientX,pointer.clientY,(pointer.target as HTMLElement)?.id,pointer.isTrusted]);
      },true);
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const status = page.locator("#status"), view = page.locator("#view"), button = page.locator("#measure");
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready"));
    expect(await status.textContent()).toContain("Ready");
    await button.click({ timeout: 5000 });
    expect(await button.getAttribute("aria-pressed")).toBe("true");
    const geometry = await view.evaluate((canvas: HTMLCanvasElement) => {
      const box = canvas.getBoundingClientRect();
      return { x: box.left + canvas.clientLeft, y: box.top + canvas.clientTop, width: canvas.clientWidth, height: canvas.clientHeight };
    });
    const center = new Vector3(...vector.center as [number, number, number]);
    const dimensions = new Box3(new Vector3(-2, -0.1, 0), new Vector3(2, 0.1, 3));
    const selected = vector.points.map(values => new Vector3(...values as [number, number, number]));
    expect(dimensions.containsPoint(selected[0]!) && dimensions.containsPoint(selected[1]!)).toBe(true);
    expect(selected[0]!.distanceTo(selected[1]!)).toBe(vector.metres);
    const states=[await state()];
    for (const point of selected) {
      const projected = point.clone().sub(center).divideScalar(vector.radius)
        .applyAxisAngle(new Vector3(0, 0, 1), vector.camera.yaw)
        .applyAxisAngle(new Vector3(1, 0, 0), -vector.camera.pitch);
      const scale = Math.min(geometry.width, geometry.height) * 0.35;
      await page.mouse.click(geometry.x + geometry.width / 2 + projected.x * scale, geometry.y + geometry.height / 2 - projected.z * scale);
      states.push(await state());
    }
    const result = page.locator("#measure-status");
    try{await page.waitForFunction(() => document.querySelector("#measure-status")?.textContent?.endsWith(" m"));}catch(error){console.log(JSON.stringify({geometry,states,final:await state(),failures}));throw error;}
    console.log(JSON.stringify({geometry,states,failures}));
    const measured = await result.textContent();
    expect(Math.abs(Number(measured!.slice(0, -2)) - vector.metres)).toBeLessThan(vector.tolerance);
    await page.locator("#measure-clear").click();
    expect(await result.textContent()).toContain("Choose the first point");
    await page.locator("#measure-center").click();
    expect(await result.textContent()).toContain("Choose the second point");
    await page.locator("#new-edition").selectOption(vector.edition);
    await page.locator("#new-document").click();
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("No supported geometry"));
    expect(await result.isVisible()).toBe(false);
    expect(await button.getAttribute("aria-pressed")).toBe("false");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
