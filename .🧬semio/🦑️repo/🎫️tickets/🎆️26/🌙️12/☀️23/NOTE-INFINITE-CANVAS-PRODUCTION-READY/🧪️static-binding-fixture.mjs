import { createHash } from "node:crypto";
import { staticOfflineWorkerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs";
export const revisionA="a".repeat(32), revisionB="b".repeat(32);
export function fixture() {
 const releases={
  A:{index:'<!doctype html><meta charset="utf-8"><title>A</title><textarea aria-label="Active edit"></textarea><div data-page="A">A</div>',bridge:'export const version="A";',core:Buffer.from("0123456789ABCDEF")},
  B:{index:'<!doctype html><meta charset="utf-8"><title>B</title><textarea aria-label="Active edit"></textarea><div data-page="B">B</div>',bridge:'export const version="B";',core:Buffer.from("fedcba9876543210")}
 };
 const entry=(path,body,revision)=>({path,bytes:Buffer.byteLength(body),sha256:createHash("sha256").update(body).digest("hex"),...(revision?{revision}:{})});
 for(const [name,release] of Object.entries(releases)) {
  release.inventory=[entry("/index.html",release.index),entry("/bridge.js",release.bridge),entry("/core.bin",release.core,name==="A"?revisionA:revisionB)];
  release.worker=staticOfflineWorkerV1(release.inventory,"fixture-"+name);
 }
 return releases;
}
