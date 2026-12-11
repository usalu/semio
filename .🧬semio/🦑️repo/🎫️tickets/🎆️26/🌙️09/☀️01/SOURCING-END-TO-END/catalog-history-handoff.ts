import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, mkdir, open, realpath, rm } from "node:fs/promises";
import { basename, isAbsolute, join, relative, sep } from "node:path";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

const step = "export document downloads a semio archive that carries the curated rows";
type Count = { id: string; count: number };

/** 🔐️ Binds a passing export verdict to its exact saved bytes and requires its catalog member. */
export function verifyHistoryArchiveV1(rows: unknown, language: "en" | "de", bytes: Uint8Array) {
 assert.ok(Array.isArray(rows) && (language === "en" || language === "de"), "History verdict roster required");
 const selected = rows.filter(row => row?.step === `${language}: ${step}`);
 assert.equal(selected.length, 1, "Exactly one History export verdict required");
 const row = selected[0], e = row?.evidence;
 assert.ok(row.pass === true && e && typeof e === "object", "History export must pass");
 assert.ok(typeof e.name === "string" && /^curation-\d{8}T\d{6}Z\.semio-archive$/u.test(e.name), "Unexpected download name");
 assert.ok(typeof e.archiveFile === "string" && new RegExp(`^history-${language}-[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}-${e.name.replaceAll(".", "\\.")}$`, "u").test(e.archiveFile), "Missing unique archive filename");
 assert.ok(Number.isSafeInteger(e.size) && e.size === bytes.length && /^[a-f0-9]{64}$/u.test(e.sha256), "Missing bounded archive identity");
 const sha256 = createHash("sha256").update(bytes).digest("hex");
 assert.equal(sha256, e.sha256, "Saved archive changed since the export");
 const counts: Count[] = e.uiCounts;
 assert.ok(Array.isArray(counts) && counts.length === 2 && counts[0]?.id === "beam-kvh-c24" && counts[1]?.id === "beam-steel-ipe200" && counts.every(row => Number.isSafeInteger(row.count) && row.count > 0), "Expected both observed curated counts");
 const archive = decodeDocumentArchiveBytes(bytes);
 assert.ok(archive.parent_pack.length > 0, "Empty parent document");
 assert.deepEqual(Buffer.from(encodeDocumentArchiveBytes(archive)), Buffer.from(bytes), "Noncanonical document archive");
 assert.ok(archive.members.every((member,index) => member.ordinal === index && member.reference.artifact_id === member.owner.child_id && member.envelope_pack.length > 0), "Invalid member identity or ordinal");
 const catalog = archive.members.filter(member => member.owner.slot === "catalog");
 assert.equal(catalog.length, 1, "A single catalog child archive is required");
 return { archiveFile: e.archiveFile as string, sha256, size: bytes.length, members: archive.members.length, catalog: catalog[0]!, uiCounts: counts.map(row=>({...row})) };
}

/** 📂️ Reads the uniquely named download without following its final symlink and verifies it against the verdict. */
export async function readHistoryArchiveV1(rows: unknown, language: "en" | "de", directory: string) {
 assert.ok(Array.isArray(rows));
 const matches = rows.filter(row => row?.step === `${language}: ${step}`);
 assert.equal(matches.length, 1, "Exactly one History export verdict required");
 const file = matches[0]?.evidence?.archiveFile;
 assert.ok(typeof file === "string" && basename(file) === file && !file.includes("\\") && file.length <= 180, "Invalid archive filename");
 const root = await realpath(directory), path = join(root, file);
 const before = await lstat(path, {bigint:true});
 assert.ok(before.isFile() && !before.isSymbolicLink() && before.size > 0n && before.size <= BigInt(DOCUMENT_ARCHIVE_MAXIMUM_BYTES), "Archive must be a bounded regular file");
 const handle = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
 try {
  const started = await handle.stat({bigint:true});
  assert.ok(started.isFile() && started.dev === before.dev && started.ino === before.ino && started.size === before.size, "Archive file changed before read");
  const bytes = await handle.readFile(), after = await handle.stat({bigint:true}), named = await lstat(path, {bigint:true});
  assert.ok(named.isFile() && !named.isSymbolicLink() && [after, named].every(item => item.dev === started.dev && item.ino === started.ino && item.size === started.size && item.mtimeNs === started.mtimeNs && item.ctimeNs === started.ctimeNs), "Archive changed during read");
  return { bytes, evidence: verifyHistoryArchiveV1(rows, language, bytes) };
 } finally { await handle.close(); }
}

/** 📦️ Places the exact verified bytes at the Workflow source reference without overwriting an artifact. */
export async function stageHistoryArchiveV1(rows: unknown, language: "en" | "de", directory: string, generatedRoot: string, bundlePath: string) {
 const ticketGenerated = await realpath(join(import.meta.dir, "🗑️generated")), generated = await realpath(generatedRoot), relativeGenerated = relative(ticketGenerated, generated);
 assert.ok(!isAbsolute(relativeGenerated) && relativeGenerated !== ".." && !relativeGenerated.startsWith(".." + sep), "Generated root must belong to this ticket");
 const bundle = await realpath(bundlePath), relativeBundle = relative(generated, bundle);
 assert.ok(relativeBundle && !relativeBundle.startsWith(".."+sep) && relativeBundle !== ".." && !isAbsolute(relativeBundle), "Bundle must belong to ticket generated output");
 const { bytes, evidence } = await readHistoryArchiveV1(rows, language, directory);
 let parent = bundle;
 for (const component of ["artifacts","artifacts"]) {
  parent = join(parent, component);
  await mkdir(parent).catch(error=>{if(error.code!=="EEXIST")throw error;});
  const info = await lstat(parent);
  assert.ok(info.isDirectory() && !info.isSymbolicLink() && await realpath(parent) === parent, "Archive destination must be a real directory");
 }
 const destination = join(parent, "sourcing.semio");
 const handle = await open(destination, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL | (constants.O_NOFOLLOW ?? 0), 0o600);
 try { await handle.writeFile(bytes); await handle.sync(); } catch(error) { await handle.close(); await rm(destination,{force:true}); throw error; }
 await handle.close();
 return { destination, ...evidence };
}
