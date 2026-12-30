/** 📐️ The size every export format reports for a 96 px picture on a new document. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void, state: () => Promise<string>) => {
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  say("import", String(await page.evaluate('window.__h.importImage(96, 96, "image/png")')));
  await page.waitForTimeout(8000);
  say("after-import", await state());
  for (const format of ["PNG", "JPEG", "WebP", "SVG", "PDF"]) {
    say(format, await page.evaluate(`(async () => { const f = await window.__h.exportAs("${format}"); if (!f) return "no file"; const head = new Uint8Array(await f[1].arrayBuffer()); const text = new TextDecoder("latin1").decode(head.subarray(0, 4000)); const match = /width="[^"]*" height="[^"]*"|MediaBox *\\[[^\\]]*\\]/.exec(text); if (match) return f[0] + " " + match[0]; const i = await createImageBitmap(f[1]); return f[0] + " " + i.width + "x" + i.height; })()`));
  }
};
