import { chromium } from "playwright";
import { createHash } from "node:crypto";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
const browser = await chromium.launch({ channel: "chrome" });
const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
const page = await context.newPage();
const hash = (bytes: Uint8Array | readonly number[]) => createHash("sha256").update(Uint8Array.from(bytes)).digest("hex");
try {
  await page.goto("http://127.0.0.1:60842", { waitUntil: "domcontentloaded" });
  await page.getByText("Finished after 1 step.", { exact: true }).waitFor({ timeout: 120000 });
  const capture = async () => {
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("menuitem", { name: "Export Document", exact: true }).click()]);
    const chunks: Buffer[] = []; for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
    return decodeDocumentArchiveBytes(Buffer.concat(chunks));
  };
  const before = await capture();
  await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
  await page.getByRole("button", { name: /^n: any kind, node/ }).first().waitFor();
  await page.getByRole("status", { name: /Saved in this browser/ }).waitFor({ timeout: 120000 });
  const after = await capture();
  const metadata = (archive: typeof before) => ({ parentPack: { length: archive.parent_pack.length, hash: hash(archive.parent_pack) }, parentSpr: { length: archive.parent_spr.length, hash: hash(archive.parent_spr) }, members: archive.members.map(m => ({ ordinal: m.ordinal, reference: m.reference, owner: m.owner, envelope: { length: m.envelope_pack.length, hash: hash(m.envelope_pack) } })) });
  console.log(JSON.stringify({ browser: browser.version(), locale: "en-US", before: metadata(before), after: metadata(after) }, null, 2));
} finally { await context.close(); await browser.close(); }
