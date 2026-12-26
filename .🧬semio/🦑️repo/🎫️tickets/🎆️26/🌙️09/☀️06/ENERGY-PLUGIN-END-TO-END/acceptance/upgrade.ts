/** ⬆️ A visitor's drawing over an update of the published site (after BIM's site/upgrade.mjs): a zone drawn on the first release is still there on the second,
 * or, where its stored file cannot be read there, the visitor keeps and downloads that file and goes on; no failed request, no console error after the reload.
 * usage: repo tools exec --light bun -- <this file> <first folder> <second folder> <work folder> [en,de] ; exit 1 with a failed check. */
import {createHash} from "node:crypto";
import {createReadStream, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync} from "node:fs";
import {join, resolve} from "node:path";
import {createGunzip} from "node:zlib";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until, type Context} from "./lib.ts";
import {command, families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [first, second, work] = process.argv.slice(2, 5).map(path => resolve(path)), languages = (process.argv[5] ?? "en,de").split(","), failed = {count: 0};
mkdirSync(work!, {recursive: true});
const link = join(work!, "current"), point = (folder: string) => {rmSync(link, {force: true}); symlinkSync(folder, link, "junction");};
const releaseTrees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
const firstTrees = releaseTrees(first!), secondTrees = releaseTrees(second!);
const cores = async (folder: string, trees: string[]) => {
  const tree = trees.find(path => path.startsWith("/🔌️plugin-modules."));
  if (!tree) throw Error(`Missing component tree in ${folder}`);
  const root = join(folder, tree.slice(1));
  const names = (readdirSync(root, {recursive: true}) as string[]).filter(name => /energy_component\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(name)).sort();
  if (!names.length) throw Error(`Missing energy component in ${root}`);
  const digests = [];
  for (const name of names) {
    const stream = createReadStream(join(root, name)), hash = createHash("sha256");
    for await (const chunk of name.endsWith(".gz.bin") ? stream.pipe(createGunzip()) : stream) hash.update(chunk);
    digests.push(hash.digest("hex"));
  }
  return digests.join(",");
};
const [oldCores, newCores] = await Promise.all([cores(first!, firstTrees), cores(second!, secondTrees)]);
console.log(`[upgrade] the two releases hold ${oldCores === newCores ? "the same decoded WebAssembly cores" : "different WebAssembly cores"}`);

const zones = (context: Context) => listed(context, families().find(entry => entry.family === "zones")!);
const counts = async (context: Context, count: number) => Boolean(await until(async () => (await zones(context)).length === count, 30_000, 300));
const draw = (context: Context, x: string, name: string) => command(context, "draw-zone", {x, y: "0", width: "3", depth: "3", height: "3", name});
const stored = (context: Context): Promise<[string, number][]> => context.page.evaluate(async () => {
  const database: IDBDatabase = await new Promise(done => {const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result);});
  const store = database.transaction("documents").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll();
  const rows: [string, number][] = await new Promise(done => {values.onsuccess = () => done(keys.result.map((key, index) => [String(key).slice(0, 110), values.result[index].bytes.byteLength]));});
  database.close();
  return rows;
});

point(first!);
const {server, url} = await serveStaticSite(link);
for (const language of languages) {
  const profile = join(work!, `profile-${language}`);
  rmSync(profile, {recursive: true, force: true});
  point(first!);
  const session = await chromium.launchPersistentContext(profile, {headless: true, args, viewport: {width: 1600, height: 1000}, acceptDownloads: true, locale: language === "de" ? "de-DE" : "en-GB"});
  const page = session.pages()[0] ?? await session.newPage(), context = siteContext(page, url + "?plugin=energy", work!, `upgrade-${language}`, failed);
  const settle = async () => {context.check("ready", await ready(context)); await page.waitForTimeout(8000);};
  try {
    await page.goto(context.url);
    await settle();
    const start = (await zones(context)).length;
    context.check("zone drawn on the first release", await draw(context, "20", "Kept") && await counts(context, start + 1));
    await page.waitForTimeout(5000);
    console.log(`[upgrade] stored on the first release ${JSON.stringify(await stored(context))}`);
    point(second!);
    await page.goto("about:blank");
    await page.goto(context.url);
    await page.waitForTimeout(15_000);
    console.log(`[upgrade] return before a reload: ${context.refused.length} refused, ${context.errors.length} errors`);
    context.refused.length = context.errors.length = 0;
    const updated = await page.reload();
    await settle();
    const changedTrees = secondTrees.filter(tree => !firstTrees.includes(tree));
    const loaded: string[] = await page.evaluate(() => performance.getEntriesByType("resource").map(entry => decodeURIComponent(entry.name)));
    context.check("the page is the second release", await updated?.text() === readFileSync(join(second!, "index.html"), "utf8")
      && loaded.some(source => (changedTrees.length ? changedTrees : secondTrees).some(tree => source.includes(tree))));
    const notice = page.locator("[data-semio-unloaded-documents]").first(), blocked = await notice.isVisible().catch(() => false);
    if (blocked) {
      const before = await stored(context), waiting = page.waitForEvent("download", {timeout: 30_000}).catch(() => null);
      await context.shot("notice");
      await page.locator('[data-semio-unloaded-action="keep"]').first().click();
      await page.waitForTimeout(6000);
      context.check("the stored file is kept and work goes on", await page.locator("[data-semio-unloaded-state]").first().getAttribute("data-semio-unloaded-state").catch(() => null) === "kept");
      const button = page.locator('[data-semio-unloaded-action="download-kept"]').first();
      if (await button.isVisible().catch(() => false)) await button.click();
      const file = await waiting, bytes = file ? readFileSync(await file.path()).byteLength : 0;
      context.check("the kept file downloads unchanged in size", before.some(row => row[1] === bytes), `${bytes} of ${JSON.stringify(before.map(row => row[1]))}`);
      context.errors.length = 0;
    } else context.check("the drawing survives the update", await counts(context, start + 1), `${(await zones(context)).length} of ${start + 1}`);
    const base = (await zones(context)).length;
    context.check("drawing goes on", await draw(context, "24", "After") && await counts(context, base + 1));
    await page.waitForTimeout(5000);
    await page.reload();
    await settle();
    context.check("and is kept over a reload", await counts(context, base + 1), `${(await zones(context)).length} of ${base + 1}`);
    context.check("no notice after the reload", !await notice.isVisible().catch(() => false));
    context.check("no refused request", context.refused.length === 0, context.refused.slice(0, 3).join(" "));
    context.check("no error", context.errors.length === 0, JSON.stringify(context.errors.slice(0, 4)));
    await context.shot("end");
  } catch (error) {context.check("ran", false, String(error).split("\n")[0]);}
  await session.close();
  rmSync(profile, {recursive: true, force: true});
}
server.close();
rmSync(link, {force: true});
process.exit(failed.count ? 1 : 0);
