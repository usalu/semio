import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const app = { ...APPS["3d"], url: process.argv[2] ?? APPS["3d"].url };
const out = fileURLToPath(new URL("../🗑️generated/fem3d-mode-delay/", import.meta.url));
const browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { out, shots: out });

async function observe(label, expected, limit) {
  const settled = await x.until(async () => expected.test(await x.caption()), limit, 500);
  console.log(label, JSON.stringify({ settled, caption: await x.caption() }));
  return settled >= 0;
}

async function mode(label, expected, limit) {
  const control = x.page.getByRole("combobox", { name: "Mode", exact: true }).first();
  const choice = await x.chooseOption(control, new RegExp(label));
  if (!choice.ok) throw new Error(`Could not select ${label}: ${choice.options}`);
  return observe(label, expected, limit);
}

try {
  await x.init();
  console.log("boot", await x.boot(300000));
  await x.panel("Results", true);
  if (!await mode("Modal", /^Mode 1: .* Hz\b/, 120000)) throw new Error("Initial modal mode did not settle");
  if (!await mode("Buckling", /^Buckling mode 1: .*\d/, 120000)) throw new Error("Buckling mode did not settle");
  await x.page.waitForTimeout(35000);
  if (!await mode("Modal", /^Mode 1: .* Hz\b/, 35000)) {
    process.exitCode = 1;
    const loc = x.page.getByRole("spinbutton", { name: "Mode Index", exact: true }).first();
    if (!await loc.count()) throw new Error("Mode Index control is missing");
    const control = { loc, role: "spinbutton", label: "Mode Index" };
    await x.setField(control, 2);
    await observe("Mode Index 2", /^Mode 2: .* Hz\b/, 35000);
    await x.setField(control, 1);
    await observe("Mode Index 1", /^Mode 1: .* Hz\b/, 35000);
  }
} finally {
  await browser.close();
}
