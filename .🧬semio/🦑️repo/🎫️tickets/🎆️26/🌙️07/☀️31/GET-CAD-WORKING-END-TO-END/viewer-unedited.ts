import { assert, boot, cad, names, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Tests the untouched Demo on the same viewer role route as the edited journey. */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually } = s;
  const shape = cad(page).window(names[language].windows[0]);
  const viewer = page.locator('[id="playground.navbar.roles.viewer"]');
  const failure = Promise.withResolvers<string>();
  page.on("console", message => {
    if (message.text().startsWith("role switch to viewer failed")) failure.resolve(message.text());
  });
  try {
    await boot(s);
    await cad(page).awaitDocumentLoaded();
    const world = shape.locator("[data-instances-json]").first();
    await eventually(async () => assert.ok(JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]").length > 0), 30_000);
    await step("unedited Demo restores into viewer", async () => {
      const before = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]").map((row: { id: string }) => row.id).sort();
      await viewer.click();
      await Promise.race([eventually(async () => assert.equal(await viewer.getAttribute("aria-pressed"), "true"), 90_000), failure.promise.then(reason => { throw Error(reason); })]);
      await eventually(async () => assert.deepEqual(JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]").map((row: { id: string }) => row.id).sort(), before), 30_000);
      return { instances: before.length };
    });
  } finally { await s.context.close(); }
}
await runJourneys("viewer-unedited", journey);
