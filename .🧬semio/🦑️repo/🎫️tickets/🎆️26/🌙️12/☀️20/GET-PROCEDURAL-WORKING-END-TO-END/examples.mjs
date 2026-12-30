/** 🗂️ Opens every example the editor lists, each in a fresh profile, waits until settled and records notices, console errors and a screenshot: `examples.mjs <out.jsonl> <2d|3d>... [--only=name]`; examples already in <out.jsonl> are skipped, so a stopped run resumes; serve on 127.0.0.1:6199. */
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { base, look, open, settle } from "./matrix-browser.mjs";
const [out, ...rest] = process.argv.slice(2);
const only = rest.find((a) => a.startsWith("--only="))?.slice(7);
const done = new Set(existsSync(out) ? readFileSync(out, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line)).map((row) => `${row.editor} ${row.name}`) : []);

async function start(editor) {
  const session = await open();
  await session.page.goto(`${base}#/generation${editor}`, { timeout: 60000 });
  await session.page.getByRole("combobox").first().waitFor({ timeout: 90000 });
  const initial = await settle(session.page, 45000);
  await session.page.getByRole("combobox").first().click();
  await session.page.waitForTimeout(1000);
  return { ...session, initial };
}

for (const editor of rest.filter((a) => !a.startsWith("--"))) {
  const listing = await start(editor);
  const names = (await listing.page.locator('[role="option"]').allTextContents()).map((n) => n.trim()).filter((n) => n && n !== "No example" && (!only || n === only) && !done.has(`${editor} ${n}`));
  await listing.context.close();
  for (const name of names) {
    const row = { editor, name };
    let session;
    try {
      session = await start(editor);
      row.initial = session.initial.settled;
      session.errors.length = 0;
      await session.page.locator('[role="option"]', { hasText: name }).first().click({ timeout: 8000 });
      Object.assign(row, await settle(session.page, 90000));
      await session.page.screenshot({ path: out.replace(/\.jsonl$/, `-${editor}-${name.replace(/[^A-Za-z0-9]+/g, "_")}.png`) });
    } catch (error) {
      row.failure = String(error).slice(0, 200);
      if (session) Object.assign(row, await look(session.page).catch(() => ({})));
    }
    row.errors = [...new Set((session?.errors ?? []).map((e) => e.slice(0, 220)))].slice(0, 5);
    await session?.context.close();
    appendFileSync(out, `${JSON.stringify(row)}\n`);
    console.log(JSON.stringify(row));
  }
}
