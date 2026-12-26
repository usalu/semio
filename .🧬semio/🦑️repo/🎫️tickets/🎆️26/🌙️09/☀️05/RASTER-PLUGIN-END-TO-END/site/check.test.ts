/** 🧪️ Plants invented private values in a throwaway site and expects `check.ts` to name each one: `repo test-file <this file>`. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { brotliCompressSync, deflateSync, gzipSync } from "node:zlib";

const check = join(import.meta.dirname, "check.ts");
const cases: readonly [string, string | Buffer, RegExp][] = [
  ["path", "/Users/inventedperson/work", /local path/u],
  ["temporary", "/private/tmp/invented/source.rs", /local path/u],
  ["word", "built on Invented-Machine today", /private word/u],
  ["upper", "OWNER: INVENTEDPERSON", /private word/u],
  ["wide-little", Buffer.from("inventedperson", "utf16le"), /\(UTF-16\): private word/u],
  ["wide-big", Buffer.from("inventedperson", "utf16le").swap16(), /\(UTF-16\): private word/u],
  ["mail", "write to nobody@invented.example.org", /e-mail address/u],
  ["network", "http://192.168.77.12/store", /local network address/u],
  ["session", "local_00000000-1111-2222-3333-444444444444", /session id/u],
  ["git", "ref: refs/heads/invented", /git content/u],
];

/** 🖼️ A PNG with one compressed text chunk, a gzip file and a web font whose compressed tables hold an invented name. */
function containers(): readonly [string, Buffer][] {
  const text = Buffer.from("Author\0\0"), packed = deflateSync(Buffer.from("InventedPerson")), data = Buffer.concat([text, packed]);
  const chunk = Buffer.alloc(12 + data.length);
  chunk.writeUInt32BE(data.length, 0); chunk.write("zTXt", 4, "latin1"); data.copy(chunk, 8);
  const tables = brotliCompressSync(Buffer.from("made by inventedperson")), font = Buffer.alloc(48);
  font.write("wOF2", 0, "latin1"); font.writeUInt16BE(1, 12); font.writeUInt32BE(tables.length, 20);
  return [["picture.png", Buffer.concat([Buffer.from("\u0089PNG\r\n\u001a\n", "latin1"), chunk])], ["archive.gz", gzipSync("by inventedperson")], ["face.woff2", Buffer.concat([font, Buffer.from([1, 22]), tables])]];
}

/** 🏃️ Runs the check over one folder with only invented private words in the environment. */
function reportOf(folder: string): { errors: string[]; warnings: string[] } {
  const run = spawnSync(process.execPath, [check, folder], { encoding: "utf8", env: { ...process.env, SITE_CHECK_PRIVATE: "inventedperson,invented-machine" } });
  return JSON.parse(run.stdout) as { errors: string[]; warnings: string[] };
}

const errorsOf = (folder: string): string[] => reportOf(folder).errors;

test("every planted value is named, in text files, binary files and the packed program", () => {
  const folder = mkdtempSync(join(tmpdir(), "site-check-"));
  try {
    for (const [name, content] of cases) writeFileSync(join(folder, `${name}.bin`), content);
    mkdirSync(join(folder, "semio-parts"));
    const core = Buffer.from("\0asm\u0001\0\0\0 /Users/inventedperson/core.rs");
    writeFileSync(join(folder, "semio-parts", "0.gzpart"), gzipSync(core));
    writeFileSync(join(folder, "semio-site.json"), JSON.stringify({ entries: [], files: [{ path: "/core.wasm", bytes: core.length, sha256: createHash("sha256").update(core).digest("hex"), parts: [{ path: "/semio-parts/0.gzpart", bytes: 1 }] }] }));
    const errors = errorsOf(folder);
    for (const [name, , expected] of cases) expect(errors.some((error) => error.startsWith(`${name}.bin`) && expected.test(error)), name).toBe(true);
    expect(errors.some((error) => error.startsWith("/core.wasm") && /local path/u.test(error))).toBe(true);
    expect(errors.some((error) => /inventedperson|invented-machine/iu.test(error) && /private word/u.test(error))).toBe(false);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("names inside compressed containers are found, ticket ids only warn and third-party addresses in fonts and licences pass", () => {
  const folder = mkdtempSync(join(tmpdir(), "site-check-"));
  try {
    for (const [name, content] of containers()) writeFileSync(join(folder, name), content);
    writeFileSync(join(folder, "work.js"), "// see ticket 99/01/02/INVENTED-WORK");
    writeFileSync(join(folder, "NOTICE.txt"), "Copyright Some Author <some.author@example.org>");
    const report = reportOf(folder);
    for (const [name] of containers()) expect(report.errors.some((error) => error.startsWith(name) && /private word/u.test(error)), name).toBe(true);
    expect(report.errors.filter((error) => error.startsWith("work.js") || error.startsWith("NOTICE.txt"))).toEqual([]);
    expect(report.warnings.some((warning) => warning.startsWith("work.js") && /ticket id/u.test(warning))).toBe(true);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("harmless text that only contains a private word inside another word passes the identity scan", () => {
  const folder = mkdtempSync(join(tmpdir(), "site-check-"));
  try {
    writeFileSync(join(folder, "plain.txt"), "uninventedpersonal pkg@1.2.3 icon@2x.png 10.1.2 version post@carrois.com");
    expect(errorsOf(folder).filter((error) => error.startsWith("plain.txt"))).toEqual([]);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
