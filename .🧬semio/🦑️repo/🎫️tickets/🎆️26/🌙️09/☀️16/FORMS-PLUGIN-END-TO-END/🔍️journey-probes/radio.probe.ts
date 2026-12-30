import { Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";
test.use({ locale: "en-US", viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
test("radio", async ({ page }, info) => {
  const forms = new Forms(page, "en", info);
  await forms.open(); await forms.restore(journeyForm("en")); await forms.mode("fill"); await forms.press("start");
  const group = forms.node("forms-try.pet.select"), shot = async (name: string) => { await page.waitForTimeout(800); await page.screenshot({ path: `${process.env.SHOTS}/radio-${name}.png`, clip: { x: 0, y: 340, width: 420, height: 110 } }); };
  await shot("none");
  await page.getByRole("radio", { name: "I do", exact: true }).click();
  await forms.answer("name").click();
  await shot("chosen");
  console.log("RESULT", await group.evaluate(e => e.outerHTML.replace(/<svg.*?<\/svg>/gs, "<svg/>").slice(0, 2600)));
});
