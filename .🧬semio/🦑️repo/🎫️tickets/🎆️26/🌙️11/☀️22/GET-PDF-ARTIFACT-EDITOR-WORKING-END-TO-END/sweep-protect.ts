import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, inStorage, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { build, folder } from "./wave3-fixtures.ts";

/** 🔐️ "Protect document": after it, the saved file really asks for the password (pypdf: encrypted, opens with it, not without it or with another one) and keeps the text; the password is nowhere in browser storage.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file>` from the repo root. */
await build();
const PASSWORD = "Zq7-Kestrel-9913";
const CHECK = "import sys,pypdf\npath,password=sys.argv[1:3]\nr=pypdf.PdfReader(path)\nassert r.is_encrypted, 'the file is not encrypted'\nassert not r.decrypt(''), 'opens without a password'\nassert not r.decrypt(password+'x'), 'opens with a wrong password'\nassert r.decrypt(password), 'does not open with the password'\nassert 'Page body 1' in r.pages[0].extract_text(), 'the text is lost'\nprint('encrypted V', r.trailer['/Encrypt']['/V'], 'R', r.trailer['/Encrypt']['/R'])";

async function protect(browser: Browser) {
  const pane = await session(browser, "en-US", "protect");
  try {
    await pane.open(join(folder, "pages.pdf"));
    await pane.page.waitForTimeout(4000);
    await pane.showTab("pdf.object");
    await (await uiControl(pane.page, "pdf-protect")).click();
    const secrets = pane.page.locator('input[type="password"]');
    const asked = await secrets.first().waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
    const dialogs: string[] = [];
    // One dialog with several password fields, or one field asked twice.
    for (let round = 0; asked && round < 3 && await secrets.first().isVisible(); round++) {
      dialogs.push((await pane.page.getByRole("dialog").first().innerText().catch(() => "")).slice(0, 300));
      for (const field of await secrets.all()) await field.fill(PASSWORD);
      await secrets.first().press("Enter");
      await pane.page.waitForTimeout(4000);
    }
    await pane.shot("protect-after-dialog");
    const file = await pane.save("protected.pdf", 180_000).then(saved => saved.path, () => "");
    const run = file ? Bun.spawnSync([...python, "-c", CHECK, file, PASSWORD], { stdout: "pipe", stderr: "pipe" }) : undefined;
    verdicts.push({ step: "Protect document: the saved file asks for the password and opens only with it", pass: asked && run?.exitCode === 0, evidence: { asked, dialogs, reader: run ? `${run.stdout}${run.stderr}`.slice(-300) : "no download", notices: (await pane.notices()).slice(-4) } });
    await pane.page.waitForTimeout(8000);
    const found = await inStorage(pane.page, { password: Buffer.from(PASSWORD).toString("base64") });
    verdicts.push({ step: "Protect document: the password is nowhere in browser storage", pass: found.hits.password!.length === 0, evidence: { found: found.hits.password, searched: found.seen } });
    consoleVerdict("protect", pane);
  } finally { await pane.context.close(); }
}

await runSteps(["protect"], { protect });
