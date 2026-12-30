import { chromium } from "playwright";
const browser = await chromium.launch({ channel: "chrome" });
console.log("browser", browser.version(), "locale en-US");
for (const mode of [process.env.ARCHIVE_CONTROL ?? "edit-saved-new"]) {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  const page = await context.newPage();
  const logs: string[] = [];
  page.on("console", message => { if (["warning", "error"].includes(message.type())) logs.push(message.type() + " " + message.text()); });
  page.on("pageerror", error => logs.push("pageerror " + error.message));
  const snapshot = async () => ({ alerts: await page.getByRole("alert").allTextContents(), statuses: (await page.getByRole("status").allTextContents()).filter(Boolean), added: await page.getByRole("button", { name: /^n: any kind, node/ }).count(), preview: await page.getByText(/Finished after [01] step/).allTextContents(), body: (await page.locator("body").innerText()).split("\n").filter(line => /Opened .+ as a new document|could not be opened|not being saved/i.test(line)) });
  try {
    await page.goto("http://127.0.0.1:60842", { waitUntil: "domcontentloaded" });
    await page.getByText("Finished after 1 step.", { exact: true }).waitFor({ timeout: 120000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("menuitem", { name: "Export Document", exact: true }).click()]);
    const chunks: Buffer[] = [];
    for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
    if (mode === "edit" || mode === "edit-saved-new") { await page.getByRole("button", { name: "Add rule node", exact: true }).first().click(); await page.getByRole("button", { name: /^n: any kind, node/ }).first().waitFor(); }
    if (mode === "edit-saved-new") { await page.getByRole("status", { name: /Saved in this browser/ }).waitFor({ timeout: 120000 }); console.log(mode, "original-saved", JSON.stringify(await snapshot())); }
    if (mode === "new-document" || mode === "edit-saved-new") { await page.getByRole("menuitem", { name: "File", exact: true }).click(); await page.getByRole("menuitem", { name: "New", exact: true }).click(); await page.getByText("Finished after 0 steps.", { exact: true }).waitFor({ timeout: 120000 }); }
    console.log(mode, "before", JSON.stringify(await snapshot()));
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Document…", exact: true }).click()]);
    await chooser.setFiles({ name: download.suggestedFilename(), mimeType: "application/octet-stream", buffer: Buffer.concat(chunks) });
    await page.waitForFunction(() => /Opened .+ as a new document|This document could not be opened completely|could not be opened as a document/i.test(document.body.innerText), null, { timeout: 30000 }).catch(() => {});
    console.log(mode, "notice", JSON.stringify(await snapshot()));
    await page.waitForFunction(() => /This document could not be opened completely|Saved in this browser/i.test(document.body.innerText) && /Finished after [01] step|This document could not be opened completely/i.test(document.body.innerText), null, { timeout: 30000 }).catch(() => {});
    console.log(mode, "settled", JSON.stringify(await snapshot()), "console", JSON.stringify(logs));
  } catch (error) { console.log(mode, "error", String(error), "console", JSON.stringify(logs)); } finally { await context.close(); }
}
await browser.close();
