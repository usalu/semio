import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";

export const pdfExportNames = Object.freeze({ umbrella: "semio_hub_stdio_pdf_component.wasm", editor: "semio_hub_stdio_pdf_1_7_editors_component.wasm", legacy: "semio_hub_stdio_pdf_1_4_component.wasm", viewer: "semio_hub_stdio_pdf_1_7_viewers_component.wasm" });
export const oldPdfDigests: Readonly<Record<string, string>> = Object.freeze({ [pdfExportNames.legacy]: "626bcdcc555e6d688f390b76532023327efb1c67c949f41c47a1c49c4c64a206", [pdfExportNames.viewer]: "187ad827f018e106b146841beac99dcbfdf36abe62492cb99c3a6229baac20f8" });
type Entry = { name: string; sha256: string; stamp: { dev: string; ino: string; size: string; mtimeNs: string; ctimeNs: string } };
type Selected = Entry & { from: "old" | "fresh" };

/** 🧾️ Requires complete observed rosters and the exact retained unchanged component identities. */
export function selectPdfAssembly(old: any, fresh: any): Selected[] {
 const validate = (receipt: any, names: readonly string[]): Entry[] => {
  if (receipt?.version !== 1 || receipt.state !== "complete" || receipt.cargoFinished !== "prototype" || typeof receipt.log !== "string" || typeof receipt.target !== "string" || !Array.isArray(receipt.files) || receipt.files.length !== names.length) throw Error("Complete prototype observer receipt required");
  const files = receipt.files as Entry[];
  if (new Set(files.map(file => file?.name)).size !== names.length || names.some(name => !files.some(file => file?.name === name)) || files.some(file => !/^[0-9a-f]{64}$/u.test(file.sha256) || !file.stamp || ![file.stamp.dev,file.stamp.ino,file.stamp.size,file.stamp.mtimeNs,file.stamp.ctimeNs].every(value => typeof value === "string" && /^\d+$/u.test(value)))) throw Error("Exact observed component roster required");
  return files;
 };
 const before = validate(old, Object.values(pdfExportNames));
 const after = validate(fresh, [pdfExportNames.umbrella,pdfExportNames.editor]);
 for (const [name, hash] of Object.entries(oldPdfDigests)) if (before.find(file => file.name === name)?.sha256 !== hash) throw Error("Prior PDF shard identity differs from retained custody");
 for (const file of after) if (before.find(row => row.name === file.name)?.sha256 === file.sha256) throw Error("Export component is unchanged from the prior build");
 return [...before.filter(file => Object.hasOwn(oldPdfDigests,file.name)).map(file => ({...file,from:"old" as const})),...after.map(file => ({...file,from:"fresh" as const}))];
}

/** 🔍️ Hashes actual retained files without loading their bodies into memory. */
export async function verifySelectedSources(directory: string, rows: readonly Selected[]): Promise<void> {
 for (const row of rows) {
  const path=join(directory,row.name),before=await lstat(path,{bigint:true});
  if (!before.isFile() || before.isSymbolicLink() || before.size === 0n || before.size !== BigInt(row.stamp.size)) throw Error("Retained component must be a nonempty regular file");
  const hash=createHash("sha256"); for await (const chunk of createReadStream(path)) hash.update(chunk);
  const after=await lstat(path,{bigint:true});
  if (["dev","ino","size","mtimeNs","ctimeNs"].some(key => before[key as keyof typeof before] !== after[key as keyof typeof after]) || hash.digest("hex") !== row.sha256) throw Error(`Retained component changed or mismatched: ${row.name}`);
 }
}
