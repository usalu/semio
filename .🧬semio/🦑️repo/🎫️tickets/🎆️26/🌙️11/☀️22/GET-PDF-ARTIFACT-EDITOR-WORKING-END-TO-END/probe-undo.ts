import { session, chromium, reload } from "./journey-kit.ts";

/** 🔬️ What the shell knows of the history before and after a reload, and what undo answers. Usage as `probe-tabs.ts`. */
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  if (process.argv[3] === "same-actor") await context.addInitScript(() => { Math.random = () => 0.123456789; });
  const pane = await session(browser, "en-US", "probe-undo", undefined, { context });
  const history = () => pane.page.locator("[data-history-json]").first().getAttribute("data-history-json", { timeout: 5000 }).catch(() => null);
  await pane.page.waitForTimeout(5000);
  await pane.insertText("Undo me", "1");
  await pane.page.waitForTimeout(5000);
  console.log("before:", await history());
  if (process.argv[2] === "control") {
    await pane.press("undo");
    await pane.page.waitForTimeout(4000);
    console.log("control undo before reload, shows:", (await pane.pageText()).includes("Undo me"), await history());
    await browser.close();
    process.exit(0);
  }
  console.log("actors in archive:", await pane.page.evaluate(async () => {
    const database = await new Promise<IDBDatabase>(resolve => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
    const request = database.transaction("documents").objectStore("documents").getAll();
    const values = await new Promise<any[]>(resolve => { request.onsuccess = () => resolve(request.result); });
    database.close();
    return [...new Set(values.flatMap(value => value.archive ? [...new TextDecoder("latin1").decode(value.archive).matchAll(/(client-[a-z0-9]+|user:[^\u0000-\u001f]{1,40}|actor[-:][A-Za-z0-9#-]{3,40}|local[-:][A-Za-z0-9-]{3,30})/g)].map(match => match[0]) : []))].join(" ");
  }));
  await reload(pane.page);
  await pane.shows("Undo me", 60_000);
  await pane.page.waitForTimeout(5000);
  console.log("after reload:", await history());
  for (let press = 1; press <= 3; press++) {
    await pane.press("undo").catch((error) => console.log("press:", String(error).slice(0, 200)));
    await pane.page.waitForTimeout(3000);
    const now = JSON.parse((await history()) ?? "null");
    console.log("press", press, "shows:", (await pane.pageText()).includes("Undo me"), JSON.stringify([now?.cursor, now?.undoLabel, now?.redoLabel, now?.actionIds?.slice(-3)]));
  }
  await pane.insertText("Newer words", "1");
  await pane.page.waitForTimeout(5000);
  console.log("new edit after reload shows:", (await pane.pageText()).includes("Newer words"));
  await reload(pane.page);
  await pane.shows("Newer words", 60_000);
  console.log("second reload keeps new edit:", (await pane.pageText()).includes("Newer words"), "old edit:", (await pane.pageText()).includes("Undo me"));
  console.log("notices", JSON.stringify((await pane.notices()).slice(-3)), "faults", JSON.stringify(pane.faults.filter((f) => !/DEBUGREFUSE/.test(f)).slice(0, 4)));
} finally { await browser.close(); }
