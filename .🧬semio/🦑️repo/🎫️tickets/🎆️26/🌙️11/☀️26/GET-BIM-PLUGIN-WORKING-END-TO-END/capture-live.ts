/** 🧊️ Captures the live tree as it is into a managed checkout snapshot and drops, in the snapshot only, re-exported names whose definition no file holds.
 * usage: repo tools exec --light bun -- <this file> */
import {chmodSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {captureCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const repo = resolve(import.meta.dirname, "../../../../../../.."), os = "🧰️framework/🛍️products/💻️os/🔨️modules/";
const drops = [
  {file: os + "📡️spr/🦀️.rs", name: "decode_history_observed", within: os + "📡️spr"},
  {file: os + "🏪️store/🚪️io/📝️text/🦀️.rs", name: "parse_decoded_document_spr_observed", within: os + "🏪️store"},
];
const defines = (folder: string, name: string): boolean => readdirSync(folder, {withFileTypes: true}).some(entry =>
  entry.isDirectory() ? entry.name !== "target" && defines(join(folder, entry.name), name) : entry.name.endsWith(".rs") && readFileSync(join(folder, entry.name), "utf8").includes("fn " + name));

const snapshot = await captureCheckoutSnapshotV1({
  workspace: repo,
  signal: new AbortController().signal,
  onEvent: text => console.log("[snapshot] " + text),
  settle: async ({stage}) => {
    const written: string[] = [];
    for (const {file, name, within} of drops) {
      const target = join(stage, file), text = readFileSync(target, "utf8"), listed = new RegExp(`\\b${name}\\b,[ \\t]*|,[ \\t]*\\b${name}\\b`, "u");
      if (defines(join(stage, within), name) || !listed.test(text)) {console.log("[capture] kept " + name); continue;}
      const mode = statSync(target).mode;
      rmSync(target, {force: true});
      writeFileSync(target, text.replace(listed, ""));
      chmodSync(target, mode & 0o777);
      written.push(file);
      console.log("[capture] dropped " + name + " from " + file);
    }
    return written;
  },
});
console.log("[capture] root " + snapshot.root);
