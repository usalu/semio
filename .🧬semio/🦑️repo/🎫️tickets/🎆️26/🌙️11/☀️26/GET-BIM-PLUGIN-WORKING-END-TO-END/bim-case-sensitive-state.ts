import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { access, lstat, mkdir, mkdtemp, readFile, readdir, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

const command = promisify(execFile);
const generated = join(import.meta.dirname, "🗑️generated");
const mode = process.argv[2];
const discard = mode === "--discard-detached-long";
const setAside = mode === "--set-aside-tools-reserve";
const short = mode === "--short" || mode === "--detach-short" || setAside;
const detach = mode === "--detach" || mode === "--detach-short";
const label = short ? "sbim" : "Semio BIM State";
const state = short ? join("/Volumes", label) : generated;
const mount = short ? state : join(state, "b");
const image = join(generated, short ? "bim-short.sparseimage" : "bim-state.sparseimage");
const prior = join(generated, "b-before-apfs");
const hdiutil = (args: string[]) => command("/usr/bin/hdiutil", args, { timeout: 120_000, maxBuffer: 128 * 1024 });
const exists = (path: string) => access(path).then(() => true, () => false);

if (process.platform !== "darwin") throw Error("The isolated APFS state requires macOS");
if (mode !== undefined && !short && !detach && !discard) throw Error("Unknown isolated APFS operation");
if (state.length > 120 || image.length > 256) throw Error("The managed storage paths exceed their limits");
const attached = async () => await exists(mount) && (await lstat(mount)).dev !== (await lstat(generated)).dev;
const requireOwnMount = async () => {
  const { stdout } = await hdiutil(["info"]);
  const expected = stdout.split(/^=+$/mu).some(block =>
    block.split("\n").some(line => line.match(/^image-path\s*:\s*(.*)$/u)?.[1]?.trim() === image)
    && block.split("\n").some(line => line.trimEnd().endsWith("\t" + mount))
  );
  if (!expected) throw Error("The mount does not belong to the isolated BIM image");
};

if (discard) {
  const { stdout } = await hdiutil(["info"]);
  const paths = stdout.split("\n").map(line => line.match(/^image-path\s*:\s*(.*)$/u)?.[1]?.trim());
  if (paths.includes(image) || await attached()) throw Error("The generated long image is still attached");
  const row = await lstat(image);
  if (!row.isFile() || row.nlink !== 1) throw Error("An ordinary generated sparse image is required");
  await rm(image);
  console.log(JSON.stringify({ discarded: image, allocatedBytes: row.blocks * 512 }));
} else if (setAside) {
  await requireOwnMount();
  const tools = join(state, "b", "t");
  const anchor = JSON.parse(await readFile(join(tools, "fixed.dir"), "utf8"));
  const path = join(tools, "m", ".semio-reserve");
  const held = join(state, "bim-held-tools-reserve");
  const size = 32 * 1024 * 1024;
  const row = await lstat(path, { bigint: true });
  if (anchor.kind !== "directory-partition" || await exists(join(tools, "fixed.dmg")) || await exists(held) || !row.isFile() || row.nlink !== 1n || row.size !== BigInt(size)) throw Error("The isolated tools reserve does not match the observed directory allocation");
  const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  const digest = sha256(await readFile(path));
  const now = await lstat(path, { bigint: true });
  if (digest !== sha256(Buffer.alloc(size, 0x5a)) || now.ino !== row.ino || now.dev !== row.dev || now.mtimeNs !== row.mtimeNs) throw Error("The isolated tools reserve changed or contains unexpected data");
  await rename(path, held);
  console.log(JSON.stringify({ held, bytes: size, sha256: digest }));
} else if (detach) {
  if (!await exists(image) || !await attached()) throw Error("The isolated APFS state is not attached");
  await requireOwnMount();
  await hdiutil(["detach", mount]);
  console.log(JSON.stringify({ detached: mount, image }));
} else {
  if (short && await exists(mount)) await requireOwnMount();
  if (!short && await exists(mount) && !await attached() && (await readdir(mount)).length) {
    if (await exists(prior)) throw Error("The earlier isolated directory has already been retained");
    await rename(mount, prior);
  }
  if (!short) await mkdir(mount, { recursive: true });
  if (!await exists(image)) {
    await hdiutil(["create", "-size", "40g", "-type", "SPARSE", "-fs", "Case-sensitive APFS", "-volname", label, image]);
  }
  if (!await attached()) await hdiutil(["attach", "-nobrowse", ...short ? [] : ["-mountpoint", mount], image]);
  if (!await attached()) throw Error("The APFS state is not a separate mounted volume");
  await requireOwnMount();
  const probe = await mkdtemp(join(mount, "case-"));
  try {
    await writeFile(join(probe, "test"), "a", { flag: "wx" });
    await writeFile(join(probe, "TEST"), "b", { flag: "wx" });
  } finally {
    await rm(probe, { recursive: true });
  }
  console.log(JSON.stringify({ state, mount, image, caseSensitive: true }));
}
