import { requireNativeStorageRootCapabilityV1 } from "../../../📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import { detachDiskImageV1, listDiskImagesV1 } from "../../../💿️image-detach/🟦️.ts";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { join, resolve, sep } from "node:path";
import protocol from "../🔣️.json" with { type: "json" };

/** 🛟️ Detaches a disk image by its MOUNT POINT through the one detach port: politely, and forced only when nothing holds a file open on it; never by a device number. Before each detach (and before the force) a fresh listing must still show that mount, below `root`, backed by `expected.image`: a mount outside the root, a device path, a mount that vanished, one now backed by another image or by a protected volume is left alone. A busy image is looked at with `lsof` and is never force-detached while a process still has a file open there; unreadable holders answer `false` as well.
 * @see ../../../💿️image-detach/🟦️.ts */
export function detachDiskImageGuardedV1(mount: string, expected: Readonly<{ image: string; root: string; list?: () => ReturnType<typeof attachedDiskImagesV1> }>, run: (program: string, args: readonly string[]) => Readonly<{ status: number | null; stdout?: string | null; error?: Error }> = (program, args) => spawnSync(program, [...args], { encoding: "utf8" })): boolean {
  const rows = expected.list === undefined ? undefined : () => expected.list!().map(row => ({ image: row.image, devices: row.device === "" ? [] : [row.device], mounts: [row.target] }));
  return detachDiskImageV1({ image: expected.image, mount, root: expected.root, force: "unheld" }, { run: (program, args) => { const ran = run(program, args); return { status: ran.status, stdout: ran.stdout ?? "", message: ran.error?.message ?? "" }; }, ...rows === undefined ? {} : { list: rows } }).detached;
}

/** 🧲️ Lists the attached macOS disk images through the system tool, deepest backing file first. */
export function attachedDiskImagesV1(): readonly Readonly<{ image: string; target: string; device: string }>[] {
  return (listDiskImagesV1() ?? []).flatMap(row => {
    const target = row.mounts[0] ?? row.devices[0];
    return target === undefined ? [] : [{ image: row.image, target, device: row.devices[0] ?? "" }];
  }).sort((left, right) => right.image.length - left.image.length);
}

/** 🔎️ Tells whether a tree may hold a disk image file; a tree too large to walk within the bound counts as holding one, so the kernel roster decides. */
export function mayHoldDiskImageV1(root: string, bound = 20000): boolean {
  const pending = [root];
  let seen = 0;
  while (pending.length) {
    const directory = pending.pop()!;
    let names: import("node:fs").Dirent[];
    try { names = readdirSync(directory, { withFileTypes: true }); } catch { continue; }
    for (const entry of names) {
      if (++seen > bound) return true;
      if (/\.(dmg|sparseimage|sparsebundle|img|cdr|iso)$/iu.test(entry.name)) return true;
      if (entry.isDirectory()) pending.push(join(directory, entry.name));
    }
  }
  return false;
}

/** 💿️ Detaches every disk image whose backing file lives under the root, nested images first. */
export function detachDiskImagesUnderV1(root: string): readonly string[] {
  let real = resolve(root);
  try { real = realpathSync(real); } catch {}
  requireNativeStorageRootCapabilityV1(real, "detach-images");
  if (!mayHoldDiskImageV1(real)) return [];
  const prefix = real + sep, detached: string[] = [];
  for (const { image, target } of attachedDiskImagesV1()) {
    if (!image.startsWith(prefix)) continue;
    if (detachDiskImageGuardedV1(target, { image, root: real })) detached.push(image);
  }
  return detached;
}

/** 🏚️ What one folder on the way to an attached image says: the process its `owner.json` names, or that the file is there but names none that can be read, and how long the folder has been untouched. */
export type StrandedImageFactsV1 = Readonly<{ pid?: number; unreadable?: boolean; ageMilliseconds: number }>;

/** 🔎️ Picks the attached images that no live owner holds. The owner of an image is the nearest `owner.json` above it, looked for no deeper below `root` than the layout places one (`ownerDepth`): a dead process releases the image, a living or an unreadable one keeps it. Without any, the image is released once its innermost folder was untouched for the grace period. Pure and language-agnostic.
 * @see detachStrandedDiskImagesV1 */
export function strandedDiskImagesV1(root: string, attached: readonly Readonly<{ image: string; target: string; device: string }>[], facts: (folder: string) => StrandedImageFactsV1, alive: (pid: number) => boolean, graceMilliseconds: number, depth: number = protocol.layout.ownerDepth): readonly Readonly<{ image: string; target: string; device: string }>[] {
  const prefix = root + sep;
  return attached.filter(row => {
    if (!row.image.startsWith(prefix)) return false;
    const folders = row.image.slice(prefix.length).split(sep).slice(0, -1), folder = (levels: number): string => join(root, ...folders.slice(0, levels));
    for (let levels = Math.min(depth, folders.length); levels > 0; levels--) {
      const known = facts(folder(levels));
      if (known.unreadable) return false;
      if (known.pid !== undefined) return !alive(known.pid);
    }
    return facts(folder(folders.length)).ageMilliseconds > graceMilliseconds;
  });
}

/** 💿️ Detaches the images that a crashed or killed run left attached below `root` (a sandbox parent or checkout scratch directory), never forcing a busy one; the owner is the nearest `owner.json` above the image, an image without one counts once its innermost folder has been quiet for the grace period. Returns the detached images.
 * @see strandedDiskImagesV1 */
export function detachStrandedDiskImagesV1(root: string, options: Readonly<{ owner?: string; graceMilliseconds?: number; now?: number; alive?: (pid: number) => boolean; attached?: () => ReturnType<typeof attachedDiskImagesV1>; detach?: (target: string, image: string) => boolean }> = {}): readonly string[] {
  let real = resolve(root);
  try { real = realpathSync(real); } catch {}
  requireNativeStorageRootCapabilityV1(real, "detach-images");
  const attached = (options.attached ?? attachedDiskImagesV1)();
  if (!attached.length) return [];
  const now = options.now ?? Date.now(), owner = options.owner ?? protocol.layout.owner, alive = options.alive ?? ((pid: number) => { try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; } });
  const facts = (folder: string): StrandedImageFactsV1 => {
    let age = 0;
    try { age = now - statSync(folder).mtimeMs; } catch {}
    try {
      const pid = (JSON.parse(readFileSync(join(folder, owner), "utf8")) as { pid?: unknown }).pid;
      return Number.isSafeInteger(pid) && (pid as number) > 0 ? { pid: pid as number, ageMilliseconds: age } : { unreadable: true, ageMilliseconds: age };
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      return code === "ENOENT" || code === "ENOTDIR" ? { ageMilliseconds: age } : { unreadable: true, ageMilliseconds: age };
    }
  };
  const detached: string[] = [];
  for (const row of strandedDiskImagesV1(real, attached, facts, alive, options.graceMilliseconds ?? 60000)) if ((options.detach ?? ((target: string, image: string) => detachDiskImageGuardedV1(target, { image, root: real })))(row.target, row.image)) detached.push(row.image);
  return detached;
}
