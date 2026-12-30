import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, inStorage, out, rawStorage, reload, runSteps, session, verdicts } from "./journey-kit.ts";
import { build, folder, oracle, photos } from "./wave3-fixtures.ts";

/** 🔁️ Rechecks of fixed faults, each through a reload: redacted text and a removed picture are gone from the saved file and from everything the browser stored; a protected PDF after a reload offers to take the password again, saves, and the typed password is nowhere in storage.
 * A storage search counts only with its positive control: the same search must find the content before it is removed.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [redaction picture locked]` from the repo root. */
type Pane = Awaited<ReturnType<typeof session>>;
await build();
const PASSWORD = "Zq7-Kestrel-9913";
const fidelity = join(fixtures, "fidelity");
if (Bun.spawnSync([...python, join(import.meta.dir, "fidelity-oracle.py"), "fixtures", fidelity]).exitCode !== 0) throw new Error("fixtures failed");
const needle = (value: string | Uint8Array) => Buffer.from(value as never).toString("base64");
const verdict = (step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step, pass, evidence });
const pause = (pane: Pane, ms = 3000) => pane.page.waitForTimeout(ms);
const save = (pane: Pane, name: string) => pane.save(name).then(file => ({ path: file.path, error: "" }), error => ({ path: "", error: String(error).slice(0, 300) }));
const where = (found: Awaited<ReturnType<typeof inStorage>>, key: string) => found.hits[key]!.slice(0, 6);

async function withPane(browser: Browser, step: string, work: (pane: Pane) => Promise<void>, allowed?: RegExp) {
  const pane = await session(browser, "en-US", `recheck-${step}`);
  try {
    await work(pane);
    await pane.shot(`recheck-${step}`);
    consoleVerdict(`recheck ${step}`, pane, allowed);
  } finally { await pane.context.close(); }
}

/** 🧽️ Removes `content` with `remove`, then checks the saved file and the storage before and after a reload. */
async function removal(pane: Pane, label: string, content: string, gone: (path: string) => { ok: boolean; output: string }, remove: () => Promise<Record<string, unknown>>) {
  await pause(pane, 12_000);
  const control = await inStorage(pane.page, { content });
  await Bun.write(join(out, `storage-${label}-before.json`), JSON.stringify(await rawStorage(pane.page)));
  const did = await remove();
  await pause(pane, 12_000);
  const first = await save(pane, `recheck-${label}.pdf`);
  const stored = await inStorage(pane.page, { content });
  await Bun.write(join(out, `storage-${label}-after.json`), JSON.stringify(await rawStorage(pane.page)));
  const fileGone = first.path ? gone(first.path) : { ok: false, output: first.error };
  verdict(`${label}: the removed content is gone from the saved file`, fileGone.ok, { ...did, reader: fileGone.output.slice(-300), error: first.error, notices: (await pane.notices()).slice(-4) });
  verdict(`${label}: the removed content is no longer in browser storage`, control.hits.content!.length > 0 && stored.hits.content!.length === 0, { foundBeforeRemoval: where(control, "content"), foundAfterRemoval: where(stored, "content"), searched: stored.seen });
  await reload(pane.page);
  await pause(pane, 10_000);
  const second = await save(pane, `recheck-${label}-reloaded.pdf`);
  const again = second.path ? gone(second.path) : { ok: false, output: second.error };
  const after = await inStorage(pane.page, { content });
  verdict(`${label}: still gone after a reload, from the file and from storage`, again.ok && after.hits.content!.length === 0, { reader: again.output.slice(-300), error: second.error, foundAfterReload: where(after, "content") });
}

const redaction = (browser: Browser) => withPane(browser, "redaction", async pane => {
  await pane.open(join(folder, "secret.pdf"));
  await removal(pane, "redaction", needle("TOPSECRETALPHA7"), path => oracle("without", path, "TOPSECRETALPHA7"), async () => {
    await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x: "60", y: "580", width: "300", height: "40", red: "0", green: "0", blue: "0" });
    await pause(pane);
    await pane.press("apply-redactions");
    const dialog = pane.page.getByRole("dialog", { name: "Apply redactions?" });
    const asked = await dialog.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
    if (asked) await dialog.getByRole("button", { name: "Apply redactions", exact: true }).click();
    return { asked };
  });
});

const picture = (browser: Browser) => withPane(browser, "picture", async pane => {
  await pane.open(join(folder, "pictures.pdf"));
  const bytes = new Uint8Array(await Bun.file(photos.quadrants).arrayBuffer());
  await removal(pane, "picture", needle(bytes.slice(bytes.length >> 1, (bytes.length >> 1) + 48)), path => oracle("retained", path, photos.quadrants, "absent"), async () => {
    const images = await pane.page.locator(".semio-canvas-2d-host canvas").first().boundingBox();
    await (await import("./journey-kit.ts")).uiControl(pane.page, "pdf-view-fit-page").then(control => control.click());
    await pause(pane);
    const target = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
      const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
      const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
      let x0 = 1e9, y0 = 1e9, x1 = -1;
      for (let y = 0; y < canvas.height / 2; y++) for (let x = 0; x < canvas.width / 2; x++) {
        const i = (y * canvas.width + x) * 4;
        if (data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); }
      }
      const scale = rect.width / canvas.width, zoom = (x1 - x0) * scale / 80;
      return { x: rect.left + x0 * scale + 160 * zoom, y: rect.top + y0 * scale + 352 * zoom };
    });
    await pane.page.mouse.click(target.x, target.y);
    await pause(pane);
    await pane.page.keyboard.press("Delete");
    await pause(pane);
    await pane.press("remove-hidden-information");
    const dialog = pane.page.getByRole("dialog", { name: "Remove hidden information?" });
    const asked = await dialog.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
    if (asked) await dialog.getByRole("button", { name: "Remove", exact: true }).click();
    return { asked, canvas: images?.width };
  });
});

/** ↩️ The stored records are packed and cannot be searched, so this asks the editor: does undo after a reload bring redacted text back? If it does, the browser still holds it. */
const redactionUndo = (browser: Browser) => withPane(browser, "redaction-undo", async pane => {
  await pane.open(join(folder, "secret.pdf"));
  await pause(pane, 10_000);
  await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x: "60", y: "580", width: "300", height: "40", red: "0", green: "0", blue: "0" });
  await pause(pane);
  await pane.press("apply-redactions");
  const dialog = pane.page.getByRole("dialog", { name: "Apply redactions?" });
  await dialog.waitFor({ state: "visible", timeout: 30_000 });
  await dialog.getByRole("button", { name: "Apply redactions", exact: true }).click();
  await pause(pane, 12_000);
  await reload(pane.page);
  await pause(pane, 10_000);
  let back = false, presses = 0, seen = "";
  while (!back && presses < 12) {
    for (let index = 0; index < 4; index++, presses++) { await pane.press("undo").catch(() => undefined); await pause(pane, 2500); }
    const file = await save(pane, `recheck-redaction-undone-${presses}.pdf`);
    const read = file.path ? oracle("text", file.path, "1", "TOPSECRETALPHA7") : { ok: false, output: file.error };
    back = read.ok;
    seen = read.output.slice(-200);
  }
  verdict("redaction: after a reload, undo does not bring the removed text back", !back, { presses, back, reader: seen, notices: (await pane.notices()).slice(-4) });
});

const locked = (browser: Browser) => withPane(browser, "locked", async pane => {
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
  await chooser.setFiles(join(fidelity, "rich-locked.pdf"));
  const secret = pane.page.locator('input[name="secret"][type="password"]');
  await secret.waitFor({ state: "visible", timeout: 60_000 });
  await secret.fill(PASSWORD);
  await secret.press("Enter");
  await secret.waitFor({ state: "hidden", timeout: 60_000 });
  await pause(pane, 8000);
  await pane.showTab("pdf.object");
  await pane.insertText("Edit before reload", "1");
  await pause(pane, 10_000);
  const before = await inStorage(pane.page, { password: needle(PASSWORD), control: needle("Edit before reload") });
  verdict("locked: the typed password is nowhere in browser storage", before.hits.password!.length === 0 && before.hits.control!.length > 0, { password: where(before, "password"), control: where(before, "control"), searched: before.seen });
  await reload(pane.page);
  await pause(pane, 10_000);
  const kept = await pane.shows("Edit before reload", 30_000);
  const refused = await save(pane, "recheck-locked-refused.pdf");
  const band = pane.page.locator("[data-semio-save-locked]");
  const offered = await band.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
  const said = offered ? await band.textContent() : null;
  await pane.shot("recheck-locked-band");
  let resumed = { ok: false, output: "no band" }, asks = 0;
  if (offered) {
    const download = pane.page.waitForEvent("download", { timeout: 180_000 }).catch(() => null);
    await band.getByRole("button", { name: "Enter password", exact: true }).click();
    for (; asks < 2; asks++) {
      await secret.waitFor({ state: "visible", timeout: 120_000 });
      await secret.fill(PASSWORD);
      await secret.press("Enter");
      await pause(pane, 1000);
    }
    const file = await download;
    if (file) {
      const path = join(out, "recheck-locked-resumed.pdf");
      await file.saveAs(path);
      const run = Bun.spawnSync([...python, join(import.meta.dir, "fidelity-oracle.py"), "dump", path, PASSWORD]);
      const dump = run.exitCode === 0 ? JSON.parse(run.stdout.toString()) as { encrypted: boolean; pages: { text: string }[]; fields: Record<string, string>; attachments: Record<string, string[]> } : null;
      resumed = { ok: dump !== null && dump.encrypted && dump.pages[0]!.text.includes("Edit before reload") && dump.fields.name === "Rich value" && "rich.txt" in dump.attachments, output: JSON.stringify(dump).slice(0, 600) };
    } else resumed = { ok: false, output: "no download after the password was entered twice" };
  }
  verdict("locked: after a reload the edit is there, Save says why it cannot write and takes the password again", kept && offered && resumed.ok, { kept, saveBeforePassword: refused.error || "downloaded", band: said, asks, saved: resumed.output, notices: (await pane.notices()).slice(-4) });
  const after = await inStorage(pane.page, { password: needle(PASSWORD) });
  verdict("locked: the password entered again is nowhere in browser storage", after.hits.password!.length === 0, { password: where(after, "password") });
}, /save-declined-security|file-save-failed|could not be saved/u);

await runSteps(["redaction", "redaction-undo", "picture", "locked"], { redaction, "redaction-undo": redactionUndo, picture, locked });
