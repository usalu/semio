import { requireNativeStorageRootCapabilityV1 } from "../../../📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import { parseNativeImageHoldersV1 } from "../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { join, resolve, sep } from "node:path";

/** 🛟️ Detaches a disk image politely and forces it only when nothing holds a file open on it: a busy image is looked at with `lsof` on its mount point and is never force-detached while a process still has open files there (its writers would lose data); when the holders cannot be read the answer is `false` as well. `device` is what `hdiutil` detaches (a device or the mount point), `mount` is what `lsof` looks at. */
export function detachDiskImageGuardedV1(device: string, mount: string = device, run: (program: string, args: readonly string[]) => Readonly<{ status: number | null; stdout?: string | null; error?: Error }> = (program, args) => spawnSync(program, [...args], { encoding: "utf8" })): boolean {
  if (run("/usr/bin/hdiutil", ["detach", device]).status === 0) return true;
  const listing = run("lsof", ["-F", "pc", "+f", "--", mount]);
  if (listing.error !== undefined || (listing.status !== 0 && listing.status !== 1)) return false;
  if (parseNativeImageHoldersV1(listing.status === 0 ? listing.stdout ?? "" : "").length > 0) return false;
  return run("/usr/bin/hdiutil", ["detach", "-force", device]).status === 0;
}

/** 🧲️ Lists the attached macOS disk images through the system tool, deepest backing file first. */
export function attachedDiskImagesV1(): readonly Readonly<{ image: string; target: string; device: string }>[] {
  if (process.platform !== "darwin") return [];
  const info = spawnSync("/usr/bin/hdiutil", ["info", "-plist"], { encoding: "utf8" });
  if (info.status !== 0) return [];
  const json = spawnSync("/usr/bin/plutil", ["-convert", "json", "-o", "-", "-"], { input: info.stdout, encoding: "utf8" });
  if (json.status !== 0) return [];
  const rows = (JSON.parse(json.stdout) as { images?: { "image-path"?: string; "system-entities"?: { "mount-point"?: string; "dev-entry"?: string }[] }[] }).images ?? [];
  return rows.flatMap((row) => {
    const entities = row["system-entities"] ?? [], target = entities.find((entity) => entity["mount-point"])?.["mount-point"] ?? entities[0]?.["dev-entry"];
    if (!row["image-path"] || !target) return [];
    let image = row["image-path"];
    try { image = realpathSync(image); } catch {}
    const device = (entities.find((entity) => entity["dev-entry"])?.["dev-entry"] ?? "").replace(/s[0-9]+$/u, "");
    return [{ image, target, device }];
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
    if (detachDiskImageGuardedV1(target)) detached.push(image);
  }
  return detached;
}

/** 🏚️ One attached disk image whose backing file lies in a unit (the first folder below the scanned root): its owner process when the unit names one, and how long the unit has been untouched. */
export type StrandedImageFactsV1 = Readonly<{ pid?: number; ageMilliseconds: number }>;

/** 🔎️ Picks the attached images that no live owner holds: those below `root` whose unit names a dead owner process, or names none and was untouched for the grace period. Pure and language-agnostic.
 * @see detachStrandedDiskImagesV1 */
export function strandedDiskImagesV1(root: string, attached: readonly Readonly<{ image: string; target: string; device: string }>[], facts: (unit: string) => StrandedImageFactsV1, alive: (pid: number) => boolean, graceMilliseconds: number): readonly Readonly<{ image: string; target: string; device: string }>[] {
  const prefix = root + sep;
  return attached.filter(row => {
    if (!row.image.startsWith(prefix)) return false;
    const unit = join(root, row.image.slice(prefix.length).split(sep)[0]!), known = facts(unit);
    return known.pid === undefined ? known.ageMilliseconds > graceMilliseconds : !alive(known.pid);
  });
}

/** 💿️ Detaches the images that a crashed or killed run left attached below `root` (a sandbox parent or checkout scratch directory), never forcing a busy one; the owner is the `owner.json` of the unit, a unit without one counts once it has been quiet for the grace period. Returns the detached images.
 * @see strandedDiskImagesV1 */
export function detachStrandedDiskImagesV1(root: string, options: Readonly<{ owner?: string; graceMilliseconds?: number; now?: number; alive?: (pid: number) => boolean; attached?: () => ReturnType<typeof attachedDiskImagesV1>; detach?: (target: string) => boolean }> = {}): readonly string[] {
  let real = resolve(root);
  try { real = realpathSync(real); } catch {}
  requireNativeStorageRootCapabilityV1(real, "detach-images");
  const attached = (options.attached ?? attachedDiskImagesV1)();
  if (!attached.length) return [];
  const now = options.now ?? Date.now(), owner = options.owner ?? "owner.json", alive = options.alive ?? ((pid: number) => { try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; } });
  const facts = (unit: string): StrandedImageFactsV1 => {
    let pid: number | undefined;
    try { pid = (JSON.parse(readFileSync(join(unit, owner), "utf8")) as { pid?: number }).pid; } catch {}
    let age = 0;
    try { age = now - statSync(unit).mtimeMs; } catch {}
    return { pid, ageMilliseconds: age };
  };
  const detached: string[] = [];
  for (const row of strandedDiskImagesV1(real, attached, facts, alive, options.graceMilliseconds ?? 60000)) if ((options.detach ?? ((target: string) => detachDiskImageGuardedV1(target)))(row.target)) detached.push(row.image);
  return detached;
}
