/** 💨️ Under a minute: open the app, add two questions, answer, submit, see the response, and print every console error. */
import { expect, Forms, journeys, test, type Language } from "../🧰️driver/🟦️.ts";

test.use({ viewport: { width: 1440, height: 900 } });

for (const { browser: locale, language } of journeys.locales as { browser: string; language: Language }[]) test.describe(`forms ${locale} smoke`, () => {
  test.use({ locale });
  test.describe.configure({ timeout: 60_000 });
  test("open, add two questions, answer, submit and see the response", async ({ page }, info) => {
    const forms = new Forms(page, language, info), answers = ["Ada", "Grace"];
    try {
      await forms.open();
      await forms.clearSteps();
      const step = await forms.addStep(), questions = [await forms.addQuestion(step, "text"), await forms.addQuestion(step, "text")];
      const before = (await forms.storedResponses()).length;
      await forms.mode("fill");
      await expect(forms.node("forms-try.start").or(forms.answer(questions[0]!)).first()).toBeVisible();
      if (await forms.node("forms-try.start").count()) await forms.press("start");
      for (const [index, question] of questions.entries()) await forms.write(question, answers[index]!);
      for (let turn = 0; turn < 3 && !(await forms.node("forms-try.submit").isVisible()); turn++) await forms.press("next");
      await forms.press("submit");
      await forms.mode("responses");
      await forms.view("single");
      await expect(forms.node("forms-responses.position")).toContainText(`1 / ${before + 1}`);
      for (const answer of answers) await expect(forms.node("forms-responses")).toContainText(answer);
    } finally {
      console.log(`known issues (${locale}): ${forms.complaints.known.length ? `\n${forms.complaints.known.join("\n")}` : "none"}`);
      console.log(`console errors (${locale}): ${forms.complaints.list.length ? `\n${forms.complaints.list.join("\n")}` : "none"}`);
    }
    expect(forms.complaints.list).toEqual([]);
  });
});
