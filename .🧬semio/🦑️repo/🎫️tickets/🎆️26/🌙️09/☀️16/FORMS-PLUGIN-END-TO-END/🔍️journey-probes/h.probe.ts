import { Forms, backup, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const listen = (page: any) => page.on("console", (m: any) => console.log(m.type(), m.text().slice(0, 900)));
for (const size of [10, 60_000, 300_000, 1_650_000]) test(`next after an image of ${size}`, async ({ page }, info) => {
  const forms = new Forms(page, "en", info), title = "Image";
  await forms.open();
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><!--${"x".repeat(size)}--><rect width="8" height="8" fill="blue"/></svg>`, src = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;
  await forms.restore(backup("probe", title, { steps: [
    { id: "one", title, blocks: [{ id: "gallery", kind: "multi", appearance: "images", label: title, options: [{ value: "blue", label: "Blue", src }] }] },
    { id: "two", title: "Two", blocks: [{ id: "comment", kind: "text", label: "Comment" }] },
  ] }));
  await forms.mode("fill");
  listen(page);
  await forms.node("forms-try.gallery.blue.toggle").click();
  await page.waitForTimeout(3000);
  console.log("--- next");
  const from = Date.now();
  await forms.press("next");
  await forms.answer("comment").waitFor({ timeout: 40_000 }).then(() => console.log(`RESULT ${size} ok ${Date.now() - from} ms`), () => console.log(`RESULT ${size} STUCK`));
});
test("answers twice", async ({ page }, info) => {
  const forms = new Forms(page, "en", info), form = journeyForm("en");
  await forms.open();
  await forms.restore(form);
  const file = Buffer.from(JSON.stringify({ schema: "forms.answers", responses: journeyForm("en", {}, 1).responses }));
  listen(page);
  for (const turn of [1, 2, 3]) {
    console.log("--- import", turn);
    await forms.importAnswers(file);
    for (let i = 0; i < 12; i++) { await page.waitForTimeout(500); const texts = await page.locator("[data-semio-transient-notice]").allTextContents(); if (texts.length) { console.log("RESULT", turn, i, texts.join(" | ")); break; } if (i === 11) console.log("RESULT", turn, "none"); }
    await page.waitForTimeout(6000);
  }
});
