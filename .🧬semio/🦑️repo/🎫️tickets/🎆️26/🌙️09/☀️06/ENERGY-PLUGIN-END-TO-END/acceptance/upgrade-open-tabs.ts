/** 🪟️ Exercises a saved predecessor editor while its successor waits for all controlled tabs to close. */
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, rmSync, symlinkSync} from "node:fs";
import {join, resolve} from "node:path";
import type {Page} from "playwright";
import type {WorldMeshRecord} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
import {decodeWorldMeshData} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/📦️mesh-body/🟦️.ts";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {menu} from "./files.ts";
import {ready, until, type Context} from "./lib.ts";
import {command, families, host, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [previous, candidate, work, locale = "en"] = process.argv.slice(2);
assert.ok(previous && candidate && work && (locale === "en" || locale === "de"), "Expected predecessor, candidate, work directory and optional en/de locale");
const root = resolve(work), active = join(root, "current");
const trees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
const initialTrees = trees(previous), candidateTrees = trees(candidate), replacementTrees = candidateTrees.filter(tree => !initialTrees.includes(tree));
assert.ok(replacementTrees.length, "The candidate must include at least one new release tree");
const labels = locale === "de" ? {recent: /^Zuletzt verwendet/u, save: /^Speichern\b/u} : {recent: /^Recent Documents/u, save: /^Save\b/u};
const keptZone = "Upgrade original zone", oldTabZone = "Upgrade old tab zone", newTabZone = "Upgrade new tab zone";
const family = families().find(entry => entry.family === "zones")!;
const zones = (context: Context, ...names: string[]) => until(async () => {
  const rows = await listed(context, family);
  return names.every(name => rows.some(row => row.text.includes(name)));
}, 60_000, 250);
const draw = (context: Context, x: string, name: string) => command(context, "draw-zone", {x, y: "0", width: "3", depth: "3", height: "3", name});
const geometry = async (context: Context) => {
  const value = await host(context).getAttribute("data-meshes-json");
  if (!value) return null;
  const parsed: unknown = JSON.parse(value);
  if (!Array.isArray(parsed)) return null;
  const meshes = (parsed as WorldMeshRecord[]).filter(mesh => /^energy-(surface|window)-/u.test(mesh.id));
  if (!meshes.length || meshes.some(mesh => !mesh.content && !mesh.data)) return null;
  const authored = meshes.sort((left, right) => left.id.localeCompare(right.id)).map(mesh => {
    if (!mesh.data) return [mesh.id, mesh.content];
    const body = decodeWorldMeshData(mesh.data);
    return [mesh.id, Array.from(body.positions as ArrayLike<number>), Array.from(body.indices as ArrayLike<number>)];
  });
  return JSON.stringify(authored);
};
const sameGeometry = (context: Context, expected: string) => until(async () => await geometry(context) === expected, 30_000, 250);
const dialog = (context: Context) => context.page.locator('[data-semio-documents][role="dialog"]');
const currentId = (context: Context): Promise<string | null> =>
  dialog(context).locator('[data-document-open][aria-current="true"]').getAttribute("data-document-open", {timeout: 8000}).catch(() => null);
const point = (folder: string) => {
  rmSync(active, {force: true});
  symlinkSync(resolve(folder), active, "junction");
};
const release = (page: Page, target: "controller" | "waiting", expected: string[]) => until(() => page.evaluate(async ({target, expected}) => {
  const registration = await navigator.serviceWorker.getRegistration();
  const worker = target === "controller" ? navigator.serviceWorker.controller : registration?.waiting;
  if (!worker) return false;
  return new Promise<boolean>(resolve => {
  const channel = new MessageChannel();
  const finish = (answer: boolean) => {clearTimeout(timer); channel.port1.close(); resolve(answer);};
  const timer = setTimeout(() => finish(false), 2000);
  channel.port1.onmessage = ({data}) => finish(Array.isArray(data) && data.length === expected.length && expected.every(tree => data.includes(tree)));
  worker.postMessage("semio.release", [channel.port2]);
  });
}, {target, expected}), 30_000, 250);
const archiveLink = (page: Page, id: string) => page.evaluate(async id => {
  const reply = await fetch("/semio-documents", {cache: "no-store"});
  if (!reply.ok) return null;
  const html = new DOMParser().parseFromString(await reply.text(), "text/html");
  return [...html.querySelectorAll<HTMLAnchorElement>('a[href^="/semio-documents/raw?"]')]
    .map(anchor => anchor.getAttribute("href")!)
    .find(path => new URL(path, location.origin).searchParams.get("documentId") === id) ?? null;
}, id);
const archiveBytes = async (page: Page, link: string) => {
  const bytes = await page.evaluate(async link => {
    const reply = await fetch(link, {cache: "no-store"});
    if (!reply.ok || reply.headers.get("content-type") !== "application/vnd.semio.document-archive") return null;
    return [...new Uint8Array(await reply.arrayBuffer())];
  }, link);
  if (!bytes?.length) return null;
  const body = Buffer.from(bytes);
  return {body, sha256: createHash("sha256").update(body).digest("hex")};
};
const changed = (page: Page, link: string, before: Buffer) => until(async () => {
  const next = await archiveBytes(page, link);
  return next && !next.body.equals(before) && next;
}, 30_000, 250);
const requireCheck = (context: Context, name: string, result: unknown) => {
  if (!context.check(name, result)) throw Error(name);
};

mkdirSync(root, {recursive: true});
point(previous);
const {server, url} = await serveStaticSite(active);
try {
  const browser = await chromium.launch({headless: true, args});
  try {
    const profile = await browser.newContext({locale: locale === "de" ? "de-DE" : "en-GB", viewport: {width: 1600, height: 1000}});
    const failures = {count: 0};
    const oldPage = await profile.newPage(), address = url + "?plugin=energy";
    const old = siteContext(oldPage, address, root, "upgrade-previous-tab", failures);
    await oldPage.goto(address, {waitUntil: "domcontentloaded"});
    requireCheck(old, "predecessor editor mounted", await ready(old));
    requireCheck(old, "predecessor worker controls editor", await release(oldPage, "controller", initialTrees));
    requireCheck(old, "predecessor starter model opened", await until(async () => (await listed(old, family)).length > 0, 60_000, 250));
    requireCheck(old, "predecessor model accepts a zone", await draw(old, "20", keptZone) && await zones(old, keptZone));
    requireCheck(old, "predecessor saves model and opens recent files", await menu(old, "file", labels.save) && await menu(old, "file", labels.recent));
    const id = await currentId(old);
    assert.ok(id, "Predecessor model has a current document ID");
    await oldPage.keyboard.press("Escape");
    const archive = (await until(() => archiveLink(oldPage, id), 30_000, 250))?.value;
    assert.ok(archive, "The predecessor worker exposes the exact model archive");
    const before = await archiveBytes(oldPage, archive);
    assert.ok(before, "The predecessor archive has bytes");

    const initialGeometry = (await until(() => geometry(old), 30_000, 250))?.value;
    assert.ok(initialGeometry, "The predecessor exposes its initial model geometry");

    point(candidate);
    await oldPage.evaluate(async () => {const registration = await navigator.serviceWorker.getRegistration(); if (!registration) throw Error("Missing predecessor registration"); await registration.update();});
    requireCheck(old, "candidate waits with its exact release trees", await release(oldPage, "waiting", candidateTrees));
    requireCheck(old, "predecessor still controls the open editor", await release(oldPage, "controller", initialTrees));
    const held = await archiveBytes(oldPage, archive);
    requireCheck(old, "waiting preserves the exact archive revision and bytes", held && held.sha256 === before.sha256 && held.body.equals(before.body));
    requireCheck(old, "predecessor editor remains usable while candidate waits", await draw(old, "24", oldTabZone) && await zones(old, keptZone, oldTabZone));
    const heldGeometry = (await until(async () => {const value = await geometry(old); return value && value !== initialGeometry && value;}, 30_000, 250))?.value;
    assert.ok(heldGeometry, "The predecessor exposes its model geometry");
    requireCheck(old, "predecessor saves while candidate waits", await menu(old, "file", labels.save));
    const postUpdate = (await changed(oldPage, archive, before.body))?.value;
    assert.ok(postUpdate, "The same archive changed after the held predecessor saved");
    requireCheck(old, "candidate remains waiting after the predecessor save", await release(oldPage, "waiting", candidateTrees) && await release(oldPage, "controller", initialTrees));
    requireCheck(old, "the held save remains available as exact raw bytes", await archiveLink(oldPage, id) === archive && (await archiveBytes(oldPage, archive))?.body.equals(postUpdate.body));
    console.log(JSON.stringify({id, archive, before: before.sha256, heldSave: postUpdate.sha256}));
    await oldPage.close();
    await new Promise(resolve => setTimeout(resolve, 1000));

    const newPage = await profile.newPage(), current = siteContext(newPage, address, root, "upgrade-candidate-tab", failures);
    const response = await newPage.goto(address, {waitUntil: "domcontentloaded"});
    requireCheck(current, "candidate HTML loaded", await response?.text() === readFileSync(join(candidate, "index.html"), "utf8"));
    requireCheck(current, "candidate controls the reopened editor with exact release trees", await release(newPage, "controller", candidateTrees));
    const reopened = await archiveBytes(newPage, archive);
    requireCheck(current, "candidate recovers the exact held revision and bytes", reopened && reopened.sha256 === postUpdate.sha256 && reopened.body.equals(postUpdate.body));
    requireCheck(current, "candidate editor mounted", await ready(current));
    requireCheck(current, "candidate lists previous documents", await menu(current, "file", labels.recent));
    const entries = dialog(current).locator("[data-document-open]");
    await entries.first().waitFor({timeout: 15_000});
    const ids = await entries.evaluateAll((elements: Element[]) => elements.map(element => element.getAttribute("data-document-open")));
    requireCheck(current, "candidate lists the exact predecessor document ID", ids.includes(id));
    await entries.nth(ids.indexOf(id)).click();
    requireCheck(current, "candidate opens both predecessor edits", await zones(current, keptZone, oldTabZone));
    requireCheck(current, "candidate restores all predecessor geometry", await sameGeometry(current, heldGeometry));
    requireCheck(current, "candidate app can save a third edit", await draw(current, "28", newTabZone) && await zones(current, keptZone, oldTabZone, newTabZone) && await menu(current, "file", labels.save));
    const finalGeometry = (await until(async () => {const value = await geometry(current); return value && value !== heldGeometry && value;}, 30_000, 250))?.value;
    assert.ok(finalGeometry && finalGeometry !== heldGeometry, "The third edit changes model geometry");
    const final = (await changed(newPage, archive, postUpdate.body))?.value;
    assert.ok(final, "The candidate writes to the same archive");
    await newPage.reload({waitUntil: "domcontentloaded"});
    requireCheck(current, "same-tab reload recalls all three edits", await ready(current) && await zones(current, keptZone, oldTabZone, newTabZone));
    requireCheck(current, "reload restores all three edits’ geometry", await sameGeometry(current, finalGeometry));
    requireCheck(current, "reload recalls the exact active document ID", await menu(current, "file", labels.recent) && await currentId(current) === id);
    await newPage.keyboard.press("Escape");
    requireCheck(current, "raw recovery still exposes the same archive", await archiveLink(newPage, id) === archive && (await archiveBytes(newPage, archive))?.body.equals(final.body));
    console.log(JSON.stringify({final: final.sha256}));
    current.check("no browser errors", !old.errors.length && !current.errors.length, JSON.stringify([...old.errors, ...current.errors]));
    current.check("no refused requests", !old.refused.length && !current.refused.length, [...old.refused, ...current.refused].join(" "));
    assert.equal(failures.count, 0);
  } finally {
    await browser.close();
  }
} finally {
  server.close();
  rmSync(active, {force: true});
}
