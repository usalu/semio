/** 🧰️ Serves an isolated worker replacement check to an existing browser. */
import {strict as assert} from "node:assert";
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {blake3} from "@noble/hashes/blake3.js";
import {PLUGIN_WORKER_CAPABILITY_V1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
import {writeStaticSiteStorageWorker} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import navigationLaw from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./storage-ownership.json";

const [site, previous] = process.argv.slice(2);
assert.ok(site && previous, "Expected the candidate and previous directories");
const worker = Bun.file(join(resolve(site), "storage-worker.js"));
const priorWorker = Bun.file(join(resolve(previous), "storage-worker.js"));
assert.ok(await worker.exists() && await priorWorker.exists(), "Expected both built workers");
const {controlled, online, previousTree, nextTree} = navigationLaw.heldNavigation;
const navigationWorker = new Map([
  ["navigation-old", {tree: previousTree, html: controlled}],
  ["navigation-new", {tree: nextTree, html: online}],
]);
for (const [id, {tree, html}] of navigationWorker) {
  const directory = join(resolve(site), id);
  mkdirSync(directory, {recursive:true});
  await writeStaticSiteStorageWorker(directory, {trees:[tree], large:{}}, html);
}
const documentQuery = new URLSearchParams({uri: fixture.uri, documentId: fixture.documentId});
const pictureHash = Buffer.from(blake3(Buffer.from(fixture.picture.body))).toString("hex");
const pictureQuery = new URLSearchParams({hash: pictureHash, mediaType: fixture.picture.mediaType});
const data = JSON.stringify({fixture, documentQuery: documentQuery.toString(), pictureHash, pictureQuery: pictureQuery.toString(), capability: PLUGIN_WORKER_CAPABILITY_V1, controlled, online}).replaceAll("<", "\\u003c");
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Worker replacement check</title><h1>Worker replacement check</h1><p role="status">Checking worker and browser storage</p><script type="module">
const {fixture, documentQuery, pictureHash, pictureQuery, capability, controlled, online} = ${data};
const status = document.querySelector('[role="status"]');
const check = (condition, message) => {if (!condition) throw Error(message);};
const releaseOf = worker => worker ? new URL(worker.scriptURL).searchParams.get('release') : null;
const register = (release, type, scope = '/store/') => navigator.serviceWorker.register('/storage-worker.js?release=' + release, {scope, type});
async function until(ready, message) {
  const deadline = performance.now() + 15000;
  while (!ready()) {
    check(performance.now() < deadline, message);
    await new Promise(resolve => setTimeout(resolve, 50));
  }
}
const active = (registration, release) => until(() => registration.active?.state === 'activated' && releaseOf(registration.active) === release, release + ' did not activate');
async function client(release, path = '/store/tab') {
  const frame = document.createElement('iframe');
  frame.hidden = true;
  frame.src = path;
  await new Promise(resolve => {frame.addEventListener('load', resolve, {once:true}); document.body.append(frame);});
  const page = frame.contentWindow;
  await until(() => releaseOf(page.navigator.serviceWorker.controller) === release, release + ' did not control the test client');
  return {frame, page};
}
async function pluginStoreSupported(page) {
  const channel = new MessageChannel();
  return new Promise(resolve => {
    const finish = value => {clearTimeout(timer);channel.port1.close();resolve(value);};
    const timer = setTimeout(() => finish(false), 2000);
    channel.port1.onmessage = event => finish(event.data === true);
    page.navigator.serviceWorker.controller.postMessage(capability, [channel.port2]);
  });
}
try {
  await active(await register('previous', 'module'), 'previous');
  let current = await client('previous');
  const save = await current.page.fetch('/semio-backbone?' + documentQuery, {method:'PUT',body:fixture.opening});
  check(save.ok, 'Previous worker could not save the test document');
  const picture = await current.page.fetch('/semio-blob?' + pictureQuery, {method:'PUT',body:fixture.picture.body});
  check(picture.ok && (await picture.json()).hash === pictureHash, 'Previous worker could not save the test preview');
  const candidate = await register('candidate', 'module');
  await until(() => releaseOf(candidate.waiting) === 'candidate', 'Candidate did not wait for the open client');
  check(releaseOf(current.page.navigator.serviceWorker.controller) === 'previous', 'Candidate replaced the live predecessor');
  const observed = await current.page.fetch('/semio-backbone?' + documentQuery);
  check(observed.ok && await observed.text() === fixture.opening, 'Previous worker could not read before saving');
  const heldSave = await current.page.fetch('/semio-backbone?' + documentQuery, {method:'PUT',body:fixture.heldUpgrade});
  check(heldSave.ok, 'Previous worker could not save while the update waited');
  current.frame.remove();
  await active(candidate, 'candidate');
  current = await client('candidate');
  const stored = await current.page.fetch('/semio-documents/raw?' + documentQuery);
  check(stored.ok && await stored.text() === fixture.heldUpgrade, 'Candidate worker changed the exact saved document');
  const path = '/semio-blob/' + pictureHash;
  const response = await current.page.fetch(path);
  check(response.ok && response.headers.get('content-type') === fixture.picture.mediaType && await response.text() === fixture.picture.body, 'Candidate worker changed the exact preview');
  const image = new current.page.Image();
  image.src = path;
  await image.decode();
  check(image.naturalWidth === fixture.picture.width && image.naturalHeight === fixture.picture.height, 'Browser decoded a different preview size');
  check(await pluginStoreSupported(current.page), 'Candidate worker did not report plugin-store support');
  const peer = await client('candidate');
  const archive = '/semio-backbone?' + documentQuery;
  for (const owner of [current, peer]) {
    const observed = await owner.page.fetch(archive);
    check(observed.ok && await observed.text() === fixture.heldUpgrade, 'Client did not observe the same saved revision');
  }
  const newer = await peer.page.fetch(archive, {method:'PUT',body:fixture.otherTab});
  check(newer.ok, 'The second client could not save a newer revision');
  const stale = await current.page.fetch(archive, {method:'PUT',body:fixture.staleTab});
  check(stale.status === 409 && (await stale.json()).code === 'document.changed', 'The stale client was allowed to overwrite the newer revision');
  const classic = await register('classic', 'classic');
  await until(() => releaseOf(classic.waiting) === 'classic', 'Classic worker did not wait for the open client');
  current.frame.remove();
  peer.frame.remove();
  await active(classic, 'classic');
  current = await client('classic');
  const restarted = await current.page.fetch(archive);
  check(restarted.ok && await restarted.text() === fixture.otherTab, 'Classic restart changed the exact saved document');
  const database = await new Promise((resolve, reject) => {
    const request = indexedDB.open('semio-site');
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  try {
    let remaining;
    const deadline = performance.now() + 5000;
    do {
      remaining = await new Promise((resolve, reject) => {
        const request = database.transaction('observations').objectStore('observations').count();
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      if (remaining !== 1) await new Promise(resolve => setTimeout(resolve, 50));
    } while (remaining !== 1 && performance.now() < deadline);
    check(remaining === 1, 'Closed clients still had saved revision observations');
  } finally {database.close();}
  const pathToEditor = '/index.html';
  await active(await register('navigation-old', 'module', pathToEditor), 'navigation-old');
  const editor = await client('navigation-old', pathToEditor);
  const openingTitle = html => new DOMParser().parseFromString(html, 'text/html').title;
  check(editor.page.document.title === openingTitle(controlled), 'Controlled navigation loaded the network entry instead of its embedded release');
  const update = await register('navigation-new', 'module', pathToEditor);
  await until(() => releaseOf(update.waiting) === 'navigation-new', 'Navigation update did not wait for the open editor');
  const newTab = await client('navigation-old', pathToEditor + '?doc=held');
  check(newTab.page.document.title === openingTitle(controlled), 'A newly opened tab loaded the waiting release under the previous worker');
  newTab.frame.remove();
  editor.frame.remove();
  await active(update, 'navigation-new');
  const upgraded = await client('navigation-new', pathToEditor);
  check(upgraded.page.document.title === openingTitle(online), 'The activated worker did not serve its new entry');
  status.textContent = 'Passed held upgrade, matched navigation before and after activation, exact saved edit and preview, image decoding, plugin-store capability, stale-write refusal, and classic restart with closed-client cleanup';
} catch (error) {
  status.textContent = 'Failed: ' + error.message;
}
</script></html>`;
const server = Bun.serve({hostname: "127.0.0.1", port: 0, fetch(request) {
  const url = new URL(request.url);
  if (url.pathname === "/storage-worker.js") {
    const release = url.searchParams.get("release") ?? "";
    const source = navigationWorker.has(release) ? Bun.file(join(resolve(site), release, "storage-worker.js")) : release === "previous" ? priorWorker : worker;
    return new Response(source, {headers: {"content-type": "text/javascript", "cache-control": "no-store"}});
  }
  if (url.pathname === "/") return new Response(html, {headers: {"content-type": "text/html; charset=utf-8", "cache-control": "no-store"}});
  if (url.pathname === "/index.html") return new Response(online, {headers: {"content-type": "text/html", "cache-control": "no-store"}});
  if (url.pathname === "/store/tab") return new Response("<!doctype html><title>Stored document client</title>", {headers: {"content-type": "text/html"}});
  return new Response("Worker did not handle the request", {status: 404});
}});
console.log(server.url.href);
await Bun.sleep(90000);
await server.stop(true);
