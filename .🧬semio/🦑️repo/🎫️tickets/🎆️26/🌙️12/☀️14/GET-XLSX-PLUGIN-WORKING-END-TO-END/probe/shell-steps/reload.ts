/** 🔁️ Edits a cell, waits, reloads the page: what is stored, whether the browser asks first, and what the page shows and offers afterwards. */
import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";
const data = "/Users/ueli/.l/3f08/xlsx-work/shell/data";
export default async (j: any) => {
  const parts: string[] = [];
  const stored = () => (existsSync(data) ? readdirSync(data, { recursive: true, encoding: "utf8" }) : []).filter((name) => statSync(join(data, name)).isFile()).map((name) => `${name}=${statSync(join(data, name)).size}`);
  parts.push(`stored before\n  ${stored().join("\n  ")}`);
  await j.cell("Data", "B2").click({ timeout: 10_000 });
  await j.page.waitForTimeout(800);
  await j.page.keyboard.type("4711"); await j.page.keyboard.press("Enter");
  await j.page.waitForTimeout(6_000);
  parts.push(`B2 shows ${await j.shown("Data", "B2")}; url ${j.page.url()}`, `stored after the edit\n  ${stored().join("\n  ")}`);
  let asked = "";
  const answer = (dialog: any) => { asked = dialog.type(); void dialog.accept(); };
  j.page.on("dialog", answer);
  await j.page.reload(); await j.page.waitForTimeout(20_000);
  j.page.off("dialog", answer);
  parts.push(`dialog before the reload: ${asked || "none"}; url ${j.page.url()}`, `page after: ${(await j.page.locator("body").innerText()).replaceAll("\n", " | ").slice(0, 700)}`, `stored after the reload\n  ${stored().join("\n  ")}`);
  await j.shot("after-reload");
  return parts.join("\n");
};
