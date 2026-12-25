import { expect, test } from "bun:test";
import { createDriver } from "../bim-editor-driver.ts";
import { fakePage } from "../bim-fake-page.ts";

/** 🎭️ The fake page with a Format field that is a choice offering only `ifc4`. */
function choicePage() {
  const { page, inputs } = fakePage();
  const offered = (selector: string, found: boolean): any => ({ ...page.locator(selector), first() { return this; }, count: async () => (found ? 1 : 0), waitFor: async () => { if (!found) throw new Error("timeout"); }, getAttribute: async () => "combobox" });
  return { page: { ...page, locator: (selector: string) => (selector.includes(".arg.format.input") ? offered(selector, true) : page.locator(selector)), getByRole: (role: string, query?: { name?: unknown }) => (role === "option" ? offered(`option ${String(query?.name)}`, query?.name === "ifc4") : page.getByRole(role, query)) }, inputs };
}

test("a choice that is not offered fails at once with its name, nothing typed into the field", async () => {
  const { page, inputs } = choicePage();
  await expect(createDriver(page, "http://127.0.0.1:1", "/nowhere").action("plan", "exportModel", { format: "json" })).rejects.toThrow("exportModel offers no json for format");
  expect(inputs.filter((input) => input.startsWith("type "))).toEqual([]);
});

test("an offered choice is picked", async () => {
  const { page, inputs } = choicePage();
  await createDriver(page, "http://127.0.0.1:1", "/nowhere").action("plan", "exportModel", { format: "ifc4" });
  expect(inputs).toContain("click option ifc4");
});

test("a window gets the keyboard by one click on its empty ground, never by its tab", async () => {
  const { page, inputs } = fakePage();
  const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
  await driver.focus("world");
  await driver.focus("plan");
  expect(inputs).toEqual(["key Escape", "key Escape", "left 120,240", "key Escape", "key Escape", "left 960,160"]);
});
