import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-scalar-property-edit.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("typed IFC properties preserve their declarations, units and exact undo history", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const text = await readFile(join(directory, "wall.ifc"), "utf8");
    const rows = vector.properties.map(property => {
      const value = property.type === "IFCBOOLEAN" ? "." + property.source + "." : property.source;
      const unit = property.id === 17 ? "#22" : "$";
      return "#" + property.id + "=IFCPROPERTYSINGLEVALUE('" + property.name + "',$," + property.type + "(" + value + ")," + unit + ");";
    });
    rows.push(
      "#20=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'ViewportMeasurements',$,(#17,#18,#19));",
      "#21=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#16),#20);",
      "#22=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);",
    );
    const tail = text.lastIndexOf("ENDSEC;");
    const original = Buffer.from(text.slice(0, tail) + rows.join("\n") + "\n" + text.slice(tail));
    const file = page.locator("#file"), entity = page.locator("#entity"), select = page.locator("#property-selector");
    await file.setInputFiles({ name: "typed-properties.ifc", mimeType: "application/x-ifc", buffer: original });
    await entity.selectOption(String(vector.product));
    await page.locator("#inspect-properties").click();
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const states = [await download()];
    for (const property of vector.properties) {
      await select.selectOption(String(property.id), { timeout: 5000 });
      expect(await page.locator("#property-type").textContent()).toContain(property.type);
      if (property.id === 17) expect(await page.locator("#property-type").textContent()).toContain("#22");
      if (property.type === "IFCBOOLEAN") {
        const input = page.locator("#property-boolean");
        expect(await input.inputValue()).toBe(property.source);
        await input.selectOption(property.updated);
      } else {
        const input = page.locator("#property-number");
        expect(await input.inputValue()).toBe(property.source);
        await input.fill(property.invalid!);
        await page.locator("#property-apply").click();
        await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Could not complete"));
        expect(await download()).toEqual(states.at(-1)!);
        if (property.id === 17) await page.locator("#language").selectOption("de");
        await input.fill(property.id === 17 ? property.updated.replace(".", ",") : property.updated);
      }
      await page.locator("#property-apply").click();
      const changed = await download();
      expect(changed).not.toEqual(states.at(-1)!);
      if (property.id === 17) await page.locator("#language").selectOption("en");
      states.push(changed);
    }
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-scalar-property-original.ifc"), original);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-scalar-property-edited.ifc"), states.at(-1)!);
    for (const previous of states.slice(0, -1).reverse()) {
      await page.locator("#undo").click();
      expect(await download()).toEqual(previous);
    }
    for (const property of vector.properties) {
      await select.selectOption(String(property.id));
      await page.locator("#redo").click();
      const selector = property.type === "IFCBOOLEAN" ? "#property-boolean" : "#property-number";
      await page.waitForFunction(([selector, value]) => document.querySelector<HTMLInputElement | HTMLSelectElement>(selector)?.value === value, [selector, property.updated]);
    }
    expect(await download()).toEqual(states.at(-1)!);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
