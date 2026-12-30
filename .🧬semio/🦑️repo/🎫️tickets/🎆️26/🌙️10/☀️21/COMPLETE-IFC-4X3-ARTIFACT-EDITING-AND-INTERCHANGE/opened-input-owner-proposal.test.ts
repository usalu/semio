import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { openedInputOwnerProposalV1, type OpenedInputUiProposalV1 } from "./opened-input-owner-proposal";
import { editWitnessCompleteV1, type OpenedArtifactV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";

test("proposed owner preserves typed witness port and bounded real input lifecycle", async () => {
  const browser = await chromium.launch({ headless: true });
  const page = await browser.newPage(), controller = new AbortController();
  const owner = openedInputOwnerProposalV1(page, controller.signal);
  const ui: OpenedInputUiProposalV1 = owner.ui;
  const context: OpenedArtifactV1 = { spaceId: "s", documentId: "d", locale: "en", signal: controller.signal, a: ui, b: ui };
  try {
    await page.setContent('<input id="field" value="old"><input class="duplicate"><input class="duplicate">');
    await page.evaluate(() => { (window as any).blurred = false; document.querySelector("#field")!.addEventListener("blur", () => { (window as any).blurred = true; }); });
    expect(await ui.inputValue("#field")).toBe("old");
    await ui.fill("#field", "new");
    await ui.press("#field", "Enter");
    await ui.blur("#field");
    expect(await ui.inputValue("#field")).toBe("new");
    expect(await page.evaluate(() => (window as any).blurred)).toBe(true);
    await expect(ui.fill("#field", "x".repeat(8193))).rejects.toThrow("bound");
    await expect(ui.inputValue(".duplicate")).rejects.toThrow("exactly one");
    await page.locator("#field").evaluate((element: HTMLInputElement) => { element.value = "x".repeat(8193); });
    await expect(ui.inputValue("#field")).rejects.toThrow("bound");
    expect(editWitnessCompleteV1([], context.spaceId, context.documentId)).toBe(false);
    await owner.finish();
    expect(() => ui.inputValue("#field")).toThrow("closed");
  } finally { await owner.finish(); await browser.close(); }
}, 60000);

test("proposed real owner aborts pending input and revokes page", async () => {
  const browser = await chromium.launch({ headless: true });
  const page = await browser.newPage(), controller = new AbortController();
  const owner = openedInputOwnerProposalV1(page, controller.signal);
  try {
    await page.setContent("<main></main>");
    const pending = owner.ui.fill("#missing", "value");
    setTimeout(() => controller.abort(Error("cancelled")), 50);
    await expect(pending).rejects.toThrow("cancelled");
    if (!page.isClosed()) await page.waitForEvent("close", { timeout: 5000 });
    expect(page.isClosed()).toBe(true);
  } finally { await owner.finish(); await browser.close(); }
}, 60000);

test("typed neutral mock registers every proposed owner operation", async () => {
  let value = "";
  const mock: OpenedInputUiProposalV1 = {
    observe: async () => [], canvas: async () => null,
    census: async () => ({ count: 0, rendered: 0, digest: "" }),
    click: async () => {}, press: async () => {}, chooseFiles: async () => {},
    download: async () => ({ name: "", mime: null, bytes: new Uint8Array() }),
    fill: async (_selector, next) => { value = next; },
    inputValue: async () => value, blur: async () => {},
  };
  await mock.fill("#field", "value");
  await mock.blur("#field");
  expect(await mock.inputValue("#field")).toBe("value");
});
