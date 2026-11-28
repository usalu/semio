import { strict as assert } from "node:assert";
import { basename, join } from "node:path";
import type { Browser } from "playwright";
import { out, runSteps, session, verdicts } from "./journey-kit";

const fixtureDirectory = process.env.PDF_JOURNEY_FIXTURES;
const individualSource = process.env.PDF_PROTECTED_FIXTURE;
const fixtures = fixtureDirectory && !individualSource
  ? ["encrypted-aes256", "encrypted-rc4"].map(name => ({ name, path: join(fixtureDirectory, `${name}.pdf`), password: "user", marker: "Plain Page" }))
  : [{ name: "protected-file", path: individualSource ?? join(import.meta.dir, "🗑️generated", "enc", "Rc4_40.pdf"), password: process.env.PDF_PROTECTED_PASSWORD ?? "u", marker: "Hello" }];
type ProtectedFixture = typeof fixtures[number];

async function openProtected(browser: Browser, language: "en" | "de", fixture: ProtectedFixture, cancel: boolean) {
  const step = `${language}-${fixture.name}-${cancel ? "cancel" : "retry"}`;
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", step);
  pane.page.on("console", async message => {
    if (!message.text().includes("natural-file.import-and-retirement-failed")) return;
    for (const argument of message.args().slice(1)) {
      const errors = await argument.evaluate(value => value instanceof AggregateError ? value.errors.map(error => String(error)) : []).catch(() => []);
      if (errors.length > 0) console.log(errors.join(" | "));
    }
  });
  const startingPages = await pane.pageRows();
  const startingTitle = language === "de" ? "Offenes Dokument" : "Open document";
  if (cancel) await pane.setTitle(language, startingTitle);
  const dialog = pane.page.getByRole("dialog", { name: language === "de" ? "Passwort erforderlich" : "Password required" });
  const field = dialog.locator('input[name="secret"][type="password"]');
  const pick = async (path: string) => {
    const [picker] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
    await picker.setFiles(path);
    await field.waitFor({ timeout: 60_000 });
  };
  const opened = (path: string) => pane.noticeWithCode("shell.documentTransfer.file-opened", new RegExp(basename(path).replaceAll(".", "\\."), "u"));
  await pick(fixture.path);
  assert(await field.evaluate(element => element === document.activeElement));
  assert.equal(await dialog.getByRole("alert").count(), 0);
  assert(await dialog.getByRole("button", { name: language === "de" ? "Öffnen" : "Open", exact: true }).isDisabled());
  if (cancel) {
    await field.press("Escape");
    await dialog.waitFor({ state: "hidden" });
    const notice = await pane.noticeWithCode("shell.documentTransfer.open-cancelled", new RegExp(basename(fixture.path).replaceAll(".", "\\."), "u"));
    assert(notice);
    assert.deepEqual(await pane.pageRows(), startingPages);
    assert.equal(await pane.titleValue(language), startingTitle);
  } else {
    await field.fill("wrong");
    await field.press("Enter");
    const refusal = dialog.getByRole("alert");
    await refusal.waitFor({ timeout: 60_000 });
    assert.match(await refusal.innerText(), language === "de" ? /Passwort ist falsch/u : /password is incorrect/u);
    assert.equal(await field.getAttribute("aria-invalid"), "true");
    await pane.shot(`${step}-wrong`);
    await field.fill(fixture.password);
    await field.press("Enter");
    await dialog.waitFor({ state: "hidden" });
    assert(await opened(fixture.path));
    await pane.page.waitForFunction(marker => document.body.innerText.includes(marker), fixture.marker);
    if (process.env.PDF_PROTECTED_VERIFY_SAVE !== "0") {
      const title = language === "de" ? "Geschützt gespeichert" : "Saved with a password";
      await pane.setTitle(language, title);
      const saved = await pane.save(`${step}.pdf`);
      await pick(saved.path);
      await field.fill(fixture.password);
      await field.press("Enter");
      assert(await opened(saved.path));
      const deadline = Date.now() + 15_000;
      while ((await pane.titleValue(language)) !== title && Date.now() < deadline) await pane.page.waitForTimeout(200);
      assert.equal(await pane.titleValue(language), title);
    }
  }
  verdicts.push({ step: `${language}: ${fixture.name} ${cancel ? "cancels and preserves the current document" : "refuses a wrong password and opens after retry"}`,
    pass: true, evidence: { source: basename(fixture.path), output: out } });
}

const handlers: Record<string, (browser: Browser) => Promise<void>> = {};
for (const fixture of fixtures) for (const language of ["en", "de"] as const) {
  const name = fixture.name === "protected-file" ? language : `${language}-${fixture.name}`;
  handlers[`${name}-retry`] = browser => openProtected(browser, language, fixture, false);
  handlers[`${name}-cancel`] = browser => openProtected(browser, language, fixture, true);
}
await runSteps(Object.keys(handlers), handlers);
