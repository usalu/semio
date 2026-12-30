/** 🗂️ A picture and a text file given to Import Document on a document that holds work. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void, state: () => Promise<string>) => {
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  await page.evaluate('window.__h.importImage(64, 64, "image/png")');
  await page.waitForTimeout(8000);
  say("before", await state());
  for (const [name, kind] of [["photo.png", "png"], ["notes.txt", "text"]]) {
    say("pick", await page.evaluate('window.__h.pick("Import Document")'), "accept", await page.evaluate("window.__h.picks.at(-1)?.accept"));
    await page.evaluate(([file, type]) => (type === "png" ? (window as any).__h.pattern(300, 200).convertToBlob({ type: "image/png" }) : Promise.resolve(new Blob(["hello"]))).then((blob: Blob) => (window as any).__h.give(blob, file)), [name, kind] as const);
    const discard = page.getByRole("button", { name: "Continue without saving", exact: true });
    await page.waitForTimeout(2000);
    say(name, "asked first", await discard.count());
    if (await discard.count()) await discard.click();
    for (const seconds of [2, 6]) { await page.waitForTimeout(seconds * 1000); say(name, "after", seconds, await state()); }
  }
};
