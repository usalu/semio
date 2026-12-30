import {decodeDocumentArchiveBytes} from "../../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import {createBrowserStoreV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import {openIndexedRecordStoreV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";

const report = document.querySelector("output")!;
const hex = (bytes: Uint8Array) => Array.from(bytes, value => value.toString(16).padStart(2, "0")).join("");
const sha = async (bytes: Uint8Array) => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", Uint8Array.from(bytes))));
const evidence = async (source: Uint8Array) => {
  const {parent_pack: pack, parent_spr: history, members} = decodeDocumentArchiveBytes(source);
  return {
    bytes: source.length, digest: await sha(source),
    packBytes: pack.length, packDigest: await sha(Uint8Array.from(pack)), packPrefix: hex(Uint8Array.from(pack.slice(0, 48))),
    historyBytes: history.length, historyDigest: await sha(Uint8Array.from(history)), members: members.length,
  };
};
try {
  const stores = await createBrowserStoreV1(await openIndexedRecordStoreV1());
  const libraries = await Promise.all((await stores.list()).map(async entry => {
    const saved = await stores.savedSnapshot(entry.id);
    return {schema: entry.schema, title: entry.name, thumbnail: (await stores.thumbnail(entry.id))?.length ?? 0, head: saved ? {revision: saved.head.revision, generation: saved.head.generation, ...await evidence(saved.bytes)} : null};
  }));
  const downloads = await fetch("/semio-documents").then(response => response.text());
  const downloadList = new DOMParser().parseFromString(downloads, "text/html");
  const linkRows = Array.from(downloadList.querySelectorAll<HTMLAnchorElement>("a[download][href]"));
  const archives = await Promise.all(linkRows.map(async link => {
    const response = await fetch(link.getAttribute("href")!);
    if (!response.ok) throw new Error(`archive request returned ${response.status}`);
    return evidence(new Uint8Array(await response.arrayBuffer()));
  }));
  report.textContent = JSON.stringify({libraries, archives}, null, 2);
} catch (error) {
  report.textContent = `Failed: ${error instanceof Error ? error.message : String(error)}`;
}
