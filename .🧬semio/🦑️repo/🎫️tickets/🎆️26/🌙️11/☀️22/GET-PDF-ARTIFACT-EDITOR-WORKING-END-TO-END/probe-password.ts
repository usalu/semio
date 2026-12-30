import { join } from "node:path";
import { session, chromium, reload } from "./journey-kit.ts";
import { build, folder } from "./wave3-fixtures.ts";
import { python } from "./command-python.ts";

/** 🔬️ After a reload of a protected file: does Save refuse, and do the two actions the shell offers (set a password, remove the protection) let it save? Usage: `PDF_PANE_URL=<site> bun <this> <enter|remove>` */
const way = process.argv[2] ?? "enter";
await build();
if (Bun.spawnSync([...python, join(import.meta.dir, "fidelity-oracle.py"), "fixtures", folder]).exitCode !== 0) throw new Error("fixtures failed");
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  const pane = await session(browser, "en-US", `probe-password-${way}`, undefined, { context });
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
  await chooser.setFiles(join(folder, "rich-locked.pdf"));
  const secret = pane.page.locator('input[name="secret"][type="password"]');
  await secret.waitFor({ state: "visible", timeout: 60_000 });
  await secret.fill("user");
  await secret.press("Enter");
  await secret.waitFor({ state: "hidden", timeout: 60_000 });
  await pane.page.waitForTimeout(8000);
  await reload(pane.page);
  const save = async (label: string) => {
    const file = await pane.save(`probe-${way}-${label}.pdf`).catch((error) => ({ bytes: new Uint8Array(), error: String(error).slice(0, 150) }));
    const text = new TextDecoder("latin1").decode(file.bytes);
    console.log(label, "bytes", file.bytes.byteLength, "encrypted", text.includes("/Encrypt"), "notices", JSON.stringify((await pane.notices()).slice(-2)));
    return file.bytes.byteLength;
  };
  await save("first");
  await reload(pane.page);
  await pane.page.waitForTimeout(8000);
  await pane.press(way === "enter" ? "protect-document" : "remove-protection").catch((error) => console.log("press:", String(error).slice(0, 200)));
  await pane.page.waitForTimeout(4000);
  console.log("dialog fields:", JSON.stringify(await pane.page.locator('[role="dialog"] input, [role="alertdialog"] input').evaluateAll((nodes) => nodes.map((node) => `${node.getAttribute("name") ?? node.id}:${node.getAttribute("type")}`))), "buttons", JSON.stringify(await pane.page.locator('[role="dialog"] button, [role="alertdialog"] button').allTextContents()));
  const dialog = pane.page.locator('[role="dialog"], [role="alertdialog"], [data-slot="dialog-content"]').filter({ hasText: "Protect" }).first();
  console.log("dialog text:", (await dialog.innerText().catch(() => "")).replace(/\s+/g, " ").slice(0, 300));
  const fields = pane.page.locator('input[type="password"], input[name*="assword"], input[id*="assword"]');
  console.log("password fields:", JSON.stringify(await fields.evaluateAll((nodes) => nodes.map((node) => `${node.getAttribute("name") ?? node.id}:${node.getAttribute("type")}`))));
  for (let index = 0; index < (await fields.count()); index++) await fields.nth(index).fill("user");
  await pane.page.getByRole("button", { name: /^Protect/ }).last().click().catch((error) => console.log("confirm:", String(error).slice(0, 150)));
  await pane.page.waitForTimeout(6000);
  if (!(await save("second"))) await save("third");
  console.log("faults", JSON.stringify(pane.faults.filter((f) => !/DEBUGREFUSE/.test(f)).map((f) => f.slice(0, 160)).slice(0, 5)));
} finally { await browser.close(); }
