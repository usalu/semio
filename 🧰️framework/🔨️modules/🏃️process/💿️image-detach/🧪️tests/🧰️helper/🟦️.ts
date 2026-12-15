import { statSync } from "node:fs";
import { dirname } from "node:path";
import { detachDiskImageV1, listDiskImagesV1, realPathV1 } from "../../🟦️.ts";

/** 🧹️ The cleanup of a test that attached `image` at `mount` itself: detaches it through the guarded port, politely and then by force (`force`), and answers whether it is gone. Never touches another image, whatever now sits at the mount.
 * @see ../../🟦️.ts */
export function detachTestImageV1(image: string, mount: string, force = true): boolean {
  return detachDiskImageV1({ image, mount, force: force ? "always" : "never" }).detached;
}

/** 🧹️ The cleanup of a test that only knows where its image is attached (a mount point, the backing file or a `/dev/diskN` of its own attach): looks the image up in a fresh listing and detaches exactly that one through the guarded port. Answers `{status}` like a process, 0 when it is gone or was never attached. A protected image or an unlisted target is left alone.
 * @see ../../🟦️.ts */
export function detachTestMountV1(target: string, force = true): Readonly<{ status: number; stdout: string; stderr: string }> {
  const rows = listDiskImagesV1();
  const real = realPathV1(target);
  const row = rows?.find(listed => listed.mounts.some(mount => realPathV1(mount) === real || mount === target) || listed.image === real || listed.devices.includes(target));
  if (rows === undefined) return { status: 1, stdout: "", stderr: "listing failed" };
  if (row === undefined) { const lost = mountedUnlistedV1(target); return { status: lost ? 1 : 0, stdout: "", stderr: lost ? "mounted but not listed" : "" }; }
  const done = detachDiskImageV1({ image: row.image, ...target.startsWith("/dev/") ? { device: target, deviceAttachedByCaller: true } : { mount: row.mounts.find(mount => realPathV1(mount) === real || mount === target) ?? row.mounts[0] ?? target }, force: force ? "always" : "never" });
  return { status: done.detached ? 0 : 1, stdout: "", stderr: done.message ?? done.reason ?? "" };
}

function mountedUnlistedV1(target: string): boolean {
  try { return !target.startsWith("/dev/") && statSync(target).dev !== statSync(dirname(target)).dev; } catch { return false; }
}
