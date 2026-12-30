import { session, chromium, reload, fixture } from "./journey-kit.ts";

/** 🔬️ Is a title set before a reload in the stored archive bytes, and is it shown afterwards? Usage as `probe-tabs.ts`. */
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  const pane = await session(browser, "en-US", "probe-title", undefined, { context });
  const stored = (word: string) => pane.page.evaluate(async word => {
    const database = await new Promise<IDBDatabase>(resolve => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
    const request = database.transaction("documents").objectStore("documents");
    const [keys, values] = await Promise.all([request.getAllKeys(), request.getAll()].map(wanted => new Promise<any[]>(resolve => { wanted.onsuccess = () => resolve(wanted.result); })));
    database.close();
    return keys!.flatMap((key, index) => {
      const bytes = values![index].archive as Uint8Array | undefined;
      if (!bytes || !String(key).includes("autosave")) return [];
      const text = new TextDecoder("latin1").decode(bytes);
      return [{ key: String(key).slice(-36), length: bytes.length, raw: text.split(word).length - 1, hex: text.split([...new TextEncoder().encode(word)].map(b => b.toString(16).padStart(2, "0")).join("")).length - 1 }];
    });
  }, word);
  const variant = process.argv[2] ?? "title-first";
  const fieldValue = async () => { await pane.showTab("pdf.object").catch(() => undefined); await pane.page.waitForTimeout(3000); return JSON.stringify(await pane.titleValue("en")); };
  const again = async (label: string, wait: number) => {
    await pane.page.waitForTimeout(wait);
    await reload(pane.page);
    console.log(label, "field:", await fieldValue(), "stored:", JSON.stringify(await stored("x")));
  };
  if (variant !== "early") await pane.page.waitForTimeout(4000);
  await pane.showTab("pdf.object").catch(() => undefined);
  if (variant === "text-first") {
    await pane.insertText("Body Giraffe", "1");
    await pane.page.waitForTimeout(3000);
    await pane.showTab("pdf.object").catch(() => undefined);
    await pane.setTitle("en", "Quarterly Zebra");
    await again("after title as last edit", 6000);
    await again("second reload", 6000);
  } else if (variant === "after-reload") {
    await pane.insertText("Body Giraffe", "1");
    await again("first reload", 6000);
    await pane.setTitle("en", "Quarterly Zebra");
    await again("title on the reopened document", 6000);
  } else if (variant === "uncommitted") {
    await pane.insertText("Body Giraffe", "1");
    await pane.page.waitForTimeout(3000);
    await pane.showTab("pdf.object").catch(() => undefined);
    await pane.page.getByRole("textbox", { name: "Title", exact: true }).first().fill("Quarterly Zebra");
    console.log("before:", JSON.stringify(await pane.titleValue("en")));
    if (process.argv[3] === "guard") {
      await pane.page.evaluate(() => window.addEventListener("beforeunload", event => { const field = document.activeElement as HTMLElement | null; if (field?.dataset?.draftDirty !== "true") return; field.blur(); event.preventDefault(); event.returnValue = ""; }));
      let asked = 0;
      pane.page.on("dialog", dialog => { asked++; console.log("dialog:", dialog.type()); void (asked === 1 ? dialog.dismiss() : dialog.accept()); });
      await pane.page.waitForTimeout(1000);
      await pane.page.evaluate(() => void location.reload());
      await pane.page.waitForTimeout(6000);
      console.log("after staying:", JSON.stringify(await pane.titleValue("en")), JSON.stringify(await stored("x")));
    }
    await again("typed but not left", 6000);
  } else if (variant === "file") {
    console.log("opened:", (await pane.open(fixture)).notice.slice(0, 60));
    await pane.page.waitForTimeout(5000);
    await pane.showTab("pdf.object").catch(() => undefined);
    await pane.setTitle("en", "Quarterly Zebra");
    console.log("before:", await fieldValue());
    await again("file title", 6000);
  } else {
    await pane.setTitle("en", "Quarterly Zebra");
    await again("reload at once", variant === "early" ? 6000 : 0);
  }
  console.log("faults", JSON.stringify(pane.faults.filter(f => !/DEBUGREFUSE/.test(f)).slice(0, 4)));
} finally { await browser.close(); }
