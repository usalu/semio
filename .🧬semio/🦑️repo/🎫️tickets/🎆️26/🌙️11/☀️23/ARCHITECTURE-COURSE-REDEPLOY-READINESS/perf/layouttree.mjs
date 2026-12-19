/** 🌳️ Counts the nodes that have a layout box (what the browser laid out) after a cold load. Usage: node layouttree.mjs <profile> <origin> */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin = "http://127.0.0.1:6066"] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: 1, network: false });
await s.page.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
await s.goto();
await sleep(4000);
const snap = await s.cdp.send("DOMSnapshot.captureSnapshot", { computedStyles: [] });
const d = snap.documents[0];
console.log(JSON.stringify({ domNodes: d.nodes.nodeName.length, layoutNodes: d.layout.nodeIndex.length }));
await s.browser.close();
