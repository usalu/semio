/** 🪟️ Exercises a saved predecessor editor while its successor waits for all controlled tabs to close. */
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, readFileSync, rmSync, symlinkSync} from "node:fs";
import {join, resolve} from "node:path";
import type {Page} from "playwright";
import type {WorldMeshRecord} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
import {decodeWorldMeshData} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/📦️mesh-body/🟦️.ts";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {matchesReleaseUpgradeAcceptance, releaseUpgradeAcceptance} from "../site/accept-on.ts";
import {assertRetainedReleaseTrees} from "../site/retained-release.ts";
import {pagesPayloadFiles, verifyPagesPayload} from "../site/pages-payload.ts";
import {selectArchiveLink} from "./archive-identities.ts";
import {closeLibrary, currentDocumentId} from "./document-library.ts";
import {download, menu, openFile} from "./files.ts";
import {choose, execute, ready, until, type Context} from "./lib.ts";
import {command, families, host, listed} from "./model.ts";
import {readReleaseTreeReply} from "./release-tree-reply.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [previous, candidate, work, locale = "en"] = process.argv.slice(2);
assert.ok(previous && candidate && work && (locale === "en" || locale === "de"), "Expected predecessor, candidate, work directory and optional en/de locale");
const root = resolve(work), active = join(root, "current");
const acceptance = releaseUpgradeAcceptance(previous, candidate, locale);
const acceptancePath = join(root, "upgrade-acceptance.json");
const trees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
const initialTrees = trees(previous), candidateTrees = trees(candidate), replacementTrees = candidateTrees.filter(tree => !initialTrees.includes(tree));
const keptTrees = [...new Set([...candidateTrees, ...initialTrees])];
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
const exportIdf = (context: Context) => download(context, async () => {
  if (!await choose(context, /^(Export model|Modell exportieren)$/u)) return false;
  const format = context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first();
  if (!await format.click({timeout: 10_000}).then(() => true, () => false)) return false;
  if (!await context.page.getByRole("option", {name: /^EnergyPlus IDF$/u}).first().click({timeout: 5000}).then(() => true, () => false)) return false;
  return execute(context, "export-model");
});
const runIdfOracle = async (...inputs: string[]): Promise<void> => {
  const oracle = resolve(import.meta.dirname, "../upgrade-idf-oracle.py");
  if (inputs.length === 1 && inputs[0] === "--check-runtime") {
    const child = Bun.spawn(["repo", "tools", "exec", "--light", "python3", "--", oracle, ...inputs], {stdout: "inherit", stderr: "inherit"});
    assert.equal(await child.exited, 0, "EnergyPlus IDF oracle runtime admission failed");
    return;
  }
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "python3", "--", oracle, ...inputs], {stdout: "pipe", stderr: "pipe"});
  const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  assert.equal(code, 0, `EnergyPlus IDF geometry check failed: ${stdout} ${stderr}`);
};
const point = (folder: string) => {
  rmSync(active, {force: true});
  symlinkSync(resolve(folder), active, "junction");
};
const releaseReply = async (page: Page, target: "controller" | "waiting") => readReleaseTreeReply(await page.evaluate(async target => {
  const worker = target === "controller" ? navigator.serviceWorker.controller : (await navigator.serviceWorker.getRegistration())?.waiting;
  if (!worker) return null;
  return new Promise<unknown>(resolve => {
    const channel = new MessageChannel();
    const finish = (answer: unknown) => {clearTimeout(timer); channel.port1.close(); resolve(answer);};
    const timer = setTimeout(() => finish(null), 2000);
    channel.port1.onmessage = ({data}) => finish(data);
    worker.postMessage("semio.release", [channel.port2]);
  });
}, target));
const release = (page: Page, target: "controller" | "waiting", expected: string[]) => until(async () => {
  const actual = await releaseReply(page, target);
  return actual?.length === expected.length && expected.every((tree, index) => tree === actual[index]);
}, 30_000, 250);
type ArchiveIdentity = {uri: string; id: string};
const archiveLink = async (page: Page, id: string, uri: string | null) => {
  const links = await page.evaluate(async () => {
    const reply = await fetch("/semio-documents", {cache: "no-store"});
    if (!reply.ok) return [];
    const html = new DOMParser().parseFromString(await reply.text(), "text/html");
    return [...html.querySelectorAll<HTMLAnchorElement>('a[href^="/semio-documents/raw?"]')].map(anchor => anchor.getAttribute("href")!);
  });
  return selectArchiveLink(links, new URL(page.url()).origin, id, uri);
};
const predecessorLinks = (page: Page) => page.evaluate(async () => {
  const reply = await fetch("/semio-documents", {cache: "no-store"});
  if (!reply.ok) throw Error("Predecessor recovery listing unavailable");
  const html = new DOMParser().parseFromString(await reply.text(), "text/html");
  return [...html.querySelectorAll<HTMLAnchorElement>('a[href^="/semio-documents/raw?"]')].map(anchor => anchor.getAttribute("href")!).filter(path => {
    const params = new URL(path, location.origin).searchParams;
    return !params.has("store") && !!params.get("documentId") && !!params.get("uri")?.startsWith("folder://");
  });
});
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
rmSync(acceptancePath, {force: true});
await runIdfOracle("--check-runtime");
point(previous);
const {server, url} = await serveStaticSite(active);
try {
  const browser = await chromium.launch({headless: true, args});
  try {
    const profile = await browser.newContext({locale: locale === "de" ? "de-DE" : "en-GB", viewport: {width: 1600, height: 1000}});
    const failures = {count: 0};
    const writes: ArchiveIdentity[] = [];
    profile.on("response", response => {
      const request = response.request(), target = new URL(request.url());
      const uri = target.searchParams.get("uri"), id = target.searchParams.get("documentId");
      if (target.origin === new URL(url).origin && request.method() === "PUT" && response.ok() && target.pathname === "/semio-backbone" && uri?.startsWith("folder://") && id) writes.push({uri, id});
    });
    const oldPage = await profile.newPage(), address = url + "?plugin=energy";
    const old = siteContext(oldPage, address, root, "upgrade-previous-tab", failures);
    const predecessor = await oldPage.goto(address, {waitUntil: "domcontentloaded"});
    requireCheck(old, "predecessor HTML loaded", await predecessor?.text() === readFileSync(join(previous, "index.html"), "utf8"));
    requireCheck(old, "predecessor editor mounted", await ready(old));
    const predecessorTrees = (await until(async () => {
      const actual = await releaseReply(oldPage, "controller");
      return actual && initialTrees.every((tree, index) => actual[index] === tree) &&
        actual.every(tree => existsSync(join(previous, tree.slice(1, -1)))) ? actual : null;
    }, 30_000, 250))?.value;
    assert.ok(predecessorTrees, "The predecessor worker controls the editor with its own immutable trees");
    requireCheck(old, "predecessor starter model opened", await until(async () => (await listed(old, family)).length > 0, 60_000, 250));
    const prior = new Map<string, Buffer>();
    for (const link of await predecessorLinks(oldPage)) {
      const bytes = await archiveBytes(oldPage, link);
      assert.ok(bytes, "Every listed predecessor archive is readable");
      prior.set(link, bytes.body);
    }
    const firstWrite = writes.length;
    requireCheck(old, "predecessor model accepts a zone", await draw(old, "20", keptZone) && await zones(old, keptZone));
    const observed = (await until(async () => {
      const pairs = new Map(writes.slice(firstWrite).map(write => [JSON.stringify([write.uri, write.id]), write]));
      if (pairs.size !== 1) return null;
      const identity = [...pairs.values()][0]!;
      const link = await archiveLink(oldPage, identity.id, identity.uri);
      const bytes = link && await archiveBytes(oldPage, link);
      const previous = link && prior.get(link);
      return link && bytes && (!previous || !bytes.body.equals(previous)) ? {identity, link, bytes} : null;
    }, 30_000, 250))?.value;
    assert.ok(observed, "The predecessor automatically wrote one exact folder URI and document ID after the edit");
    const {id, uri} = observed.identity, archive = observed.link, before = observed.bytes;

    const initialGeometry = (await until(() => geometry(old), 30_000, 250))?.value;
    assert.ok(initialGeometry, "The predecessor exposes its initial model geometry");

    point(candidate);
    await oldPage.evaluate(async () => {const registration = await navigator.serviceWorker.getRegistration(); if (!registration) throw Error("Missing predecessor registration"); await registration.update();});
    requireCheck(old, "candidate waits with its exact active and retained trees", await release(oldPage, "waiting", keptTrees));
    requireCheck(old, "predecessor still controls the open editor", await release(oldPage, "controller", predecessorTrees));
    const held = await archiveBytes(oldPage, archive);
    requireCheck(old, "waiting preserves the exact archive revision and bytes", held && held.sha256 === before.sha256 && held.body.equals(before.body));
    const secondWrite = writes.length;
    requireCheck(old, "predecessor editor remains usable while candidate waits", await draw(old, "24", oldTabZone) && await zones(old, keptZone, oldTabZone));
    const heldGeometry = (await until(async () => {const value = await geometry(old); return value && value !== initialGeometry && value;}, 30_000, 250))?.value;
    assert.ok(heldGeometry, "The predecessor exposes its model geometry");
    requireCheck(old, "predecessor writes the same folder and document while candidate waits", await until(async () => writes.slice(secondWrite).some(write => write.uri === uri && write.id === id), 30_000, 250));
    const postUpdate = (await changed(oldPage, archive, before.body))?.value;
    assert.ok(postUpdate, "The same archive changed after the held predecessor saved");
    requireCheck(old, "candidate remains waiting after the predecessor save", await release(oldPage, "waiting", keptTrees) && await release(oldPage, "controller", predecessorTrees));
    requireCheck(old, "the held save remains available as exact raw bytes", await archiveLink(oldPage, id, uri) === archive && (await archiveBytes(oldPage, archive))?.body.equals(postUpdate.body));
    const exported = await exportIdf(old);
    assert.ok(exported && exported.name.toLowerCase().endsWith(".idf"), "The predecessor exports its held model as IDF");
    await runIdfOracle(exported.path, join(root, "idf-predecessor"));
    requireCheck(old, "candidate remains waiting after the predecessor export", await release(oldPage, "waiting", keptTrees) && await release(oldPage, "controller", predecessorTrees));
    console.log(JSON.stringify({id, uri, archive, before: before.sha256, heldSave: postUpdate.sha256, exported: createHash("sha256").update(exported.text).digest("hex")}));
    await oldPage.close();
    assert(await until(async () => {
      const activated = await Promise.all(profile.serviceWorkers().map(worker => worker.evaluate(() => {
        const {registration} = globalThis as unknown as {registration: ServiceWorkerRegistration};
        return registration.active?.state === "activated" && registration.waiting === null;
      }).catch(() => false)));
      return activated.some(Boolean);
    }, 30_000, 250), "The successor activated after the last controlled tab closed");

    const newPage = await profile.newPage(), current = siteContext(newPage, address, root, "upgrade-candidate-tab", failures);
    const response = await newPage.goto(address, {waitUntil: "domcontentloaded"});
    requireCheck(current, "candidate HTML loaded", await response?.text() === readFileSync(join(candidate, "index.html"), "utf8"));
    requireCheck(current, "candidate controls the reopened editor with exact release trees", await release(newPage, "controller", keptTrees));
    const reopened = await archiveBytes(newPage, archive);
    requireCheck(current, "candidate recovers the exact held revision and bytes", reopened && reopened.sha256 === postUpdate.sha256 && reopened.body.equals(postUpdate.body));
    requireCheck(current, "candidate editor mounted", await ready(current));
    requireCheck(current, "candidate opens the predecessor IDF through File Open", await openFile(current, exported.path) === null);
    requireCheck(current, "candidate imports both predecessor edits", await zones(current, keptZone, oldTabZone));
    const importedGeometry = (await until(() => geometry(current), 30_000, 250))?.value;
    assert.ok(importedGeometry, "The candidate exposes imported geometry");
    const reexported = await exportIdf(current);
    assert.ok(reexported && reexported.name.toLowerCase().endsWith(".idf"), "The candidate exports the imported model as IDF");
    await runIdfOracle(reexported.path, join(root, "idf-candidate"));
    requireCheck(current, "candidate lists the imported document", await menu(current, "file", labels.recent));
    const importedId = await currentDocumentId(current);
    assert.ok(importedId && importedId !== id, "Archive import created a distinct browser-library identity");
    requireCheck(current, "candidate library closes", await closeLibrary(current));
    const importedArchive = (await until(() => archiveLink(newPage, importedId, null), 30_000, 250))?.value;
    assert.ok(importedArchive, "The imported browser document has its own recovery link");
    const importedBytes = await archiveBytes(newPage, importedArchive);
    assert.ok(importedBytes, "The imported browser document has archive bytes");
    requireCheck(current, "candidate app can save a third edit", await draw(current, "28", newTabZone) && await zones(current, keptZone, oldTabZone, newTabZone) && await menu(current, "file", labels.save));
    const finalGeometry = (await until(async () => {const value = await geometry(current); return value && value !== importedGeometry && value;}, 30_000, 250))?.value;
    assert.ok(finalGeometry && finalGeometry !== importedGeometry, "The third edit changes model geometry");
    const final = (await changed(newPage, importedArchive, importedBytes.body))?.value;
    assert.ok(final, "The candidate writes a changed browser archive");
    await newPage.reload({waitUntil: "domcontentloaded"});
    requireCheck(current, "same-tab reload recalls all three edits", await ready(current) && await zones(current, keptZone, oldTabZone, newTabZone));
    requireCheck(current, "reload restores all three edits’ geometry", await sameGeometry(current, finalGeometry));
    requireCheck(current, "reload recalls the exact active document ID", await menu(current, "file", labels.recent) && await currentDocumentId(current) === importedId);
    requireCheck(current, "candidate library closes", await closeLibrary(current));
    requireCheck(current, "raw recovery still exposes the same archive", await archiveLink(newPage, id, uri) === archive && (await archiveBytes(newPage, archive))?.body.equals(postUpdate.body) && (await archiveBytes(newPage, importedArchive))?.body.equals(final.body));
    console.log(JSON.stringify({importedId, importedArchive, imported: importedBytes.sha256, final: final.sha256}));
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
verifyPagesPayload(pagesPayloadFiles(previous));
verifyPagesPayload(pagesPayloadFiles(candidate));
assertRetainedReleaseTrees(previous, candidate);
assert(matchesReleaseUpgradeAcceptance(acceptance, previous, candidate), "The release pair changed during browser acceptance");
await Bun.write(acceptancePath, JSON.stringify(acceptance, null, 2) + "\n");
console.log(`[energy-release] passed upgrade ${acceptancePath}`);
