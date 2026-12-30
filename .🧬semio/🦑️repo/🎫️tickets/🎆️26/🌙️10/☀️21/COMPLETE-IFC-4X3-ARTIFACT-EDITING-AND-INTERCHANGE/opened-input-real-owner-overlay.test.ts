import { expect, test } from "bun:test";

const root = new URL("../../../../../../../", import.meta.url);
const adapter = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts", root);
const policy = new URL("../🧬️schema/📏️policy.json", adapter);

async function virtualOwner() {
  let source = await Bun.file(adapter).text();
  const replace = (before: string, after: string) => {
    if (source.split(before).length !== 2) throw Error("Owner overlay preimage differs");
    source = source.replace(before, after);
  };
  replace('"../🧬️schema/📏️policy.json"', JSON.stringify(policy.href));
  replace(
    '    async click(selector) { check(); await (await one(selector)).click({ timeout: policy.selectorTimeoutMs }); check(); },',
    `    async fill(selector, value) { check(); if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound"); await (await one(selector)).fill(value, { timeout: policy.selectorTimeoutMs }); check(); },
    async inputValue(selector) { check(); const value = await (await one(selector)).inputValue({ timeout: policy.selectorTimeoutMs }); if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound"); check(); return value; },
    async blur(selector) { check(); await (await one(selector)).blur({ timeout: policy.selectorTimeoutMs }); check(); },
    async click(selector) { check(); await (await one(selector)).click({ timeout: policy.selectorTimeoutMs }); check(); },`
  );
  replace(
    '    click: selector => track(() => operations.click(selector)),',
    `    fill: (selector, value) => track(() => operations.fill(selector, value)),
    inputValue: selector => track(() => operations.inputValue(selector)),
    blur: selector => track(() => operations.blur(selector)),
    click: selector => track(() => operations.click(selector)),`
  );
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  return (await import("data:text/javascript;base64," + Buffer.from(code).toString("base64"))).openedUiOwnerV1;
}

test("virtual real owner registers bounded input operations in its own lifecycle", async () => {
  const create = await virtualOwner();
  let value = "old", count = 1, blurred = false;
  const locator = {
    first: () => locator, waitFor: async () => {}, count: async () => count,
    fill: async (next: string) => { value = next; },
    inputValue: async () => value,
    blur: async () => { blurred = true; },
  };
  const page = { locator: () => locator, close: async () => {} };
  const owner = create(page, new AbortController().signal), ui = owner.ui;
  await ui.fill("#field", "new");
  expect(await ui.inputValue("#field")).toBe("new");
  await ui.blur("#field");
  expect(blurred).toBe(true);
  await expect(ui.fill("#field", "x".repeat(8193))).rejects.toThrow("bound");
  value = "x".repeat(8193);
  await expect(ui.inputValue("#field")).rejects.toThrow("bound");
  count = 2;
  await expect(ui.inputValue(".duplicate")).rejects.toThrow("exactly one");
  await owner.finish();
  expect(() => ui.inputValue("#field")).toThrow("closed");
});

test("virtual real owner drains an interrupted in-flight operation before return", async () => {
  const create = await virtualOwner();
  let release!: () => void, entered!: () => void, settled = false, finished = false, effect = false;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { release = resolve; });
  const locator = {
    first: () => locator, waitFor: async () => {}, count: async () => 1,
    fill: async () => { entered(); await held; effect = true; },
  };
  const page = { locator: () => locator, close: async () => {} };
  const controller = new AbortController(), owner = create(page, controller.signal);
  const pending = owner.ui.fill("#field", "value");
  const observed = pending.then(() => { settled = true; }, () => { settled = true; });
  await started;
  controller.abort(Error("cancelled"));
  const finish = owner.finish().then(() => { finished = true; });
  await Promise.resolve();
  await Promise.resolve();
  expect(settled).toBe(false);
  expect(finished).toBe(false);
  release();
  await expect(pending).rejects.toThrow("cancelled");
  await observed;
  await finish;
  expect(effect).toBe(true);
  expect(finished).toBe(true);
});

test("contract and known mock accept the same guarded postimage", async () => {
  const base = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/", root);
  const contract = await Bun.file(new URL("🟦️.ts", base)).text();
  const mock = await Bun.file(new URL("🧪️tests/🟦️.ts", base)).text();
  const before = "  click(selector: string): Promise<void>;";
  const after = '  fill(selector: string, value: string): Promise<void>;\n  inputValue(selector: string): Promise<string>;\n  blur(selector: string): Promise<void>;\n' + before;
  expect(contract.split(before).length).toBe(2);
  const postimage = contract.replace(before, after);
  expect(postimage).toContain("  fill(selector: string, value: string): Promise<void>;");
  expect(postimage).toContain("  inputValue(selector: string): Promise<string>;");
  expect(postimage).toContain("  blur(selector: string): Promise<void>;");
  const mockBefore = "click: async () => {}, press: async () => {}, chooseFiles: async () => {}";
  const mockAfter = "fill: async () => {}, inputValue: async () => '', blur: async () => {}, " + mockBefore;
  expect(mock.split(mockBefore).length).toBe(3);
  expect(mock.replaceAll(mockBefore, mockAfter).split(mockAfter).length).toBe(3);
});
