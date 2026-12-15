/** 🧪️ An image with open writers is never force-detached. */
import { expect, test } from "bun:test";
import { detachDiskImageGuardedV1 } from "../../🖼️images/🟦️.ts";

const script = (rows: Record<string, { status: number | null; stdout?: string; error?: Error }>) => {
  const calls: string[] = [];
  return { calls, run: (program: string, args: readonly string[]) => { const key = program.split("/").pop() + " " + args.join(" "); calls.push(key); return rows[key] ?? { status: 99 }; } };
};

const ROOT = "/sandbox/root", MOUNT = "/sandbox/root/.cache/b/n/m", IMAGE = "/sandbox/root/.cache/b/n/fixed.dmg";
const listing = (rows: readonly { image: string; target: string }[]) => () => rows.map(row => ({ ...row, device: "/dev/disk9" }));
const expected = (rows: readonly { image: string; target: string }[] = [{ image: IMAGE, target: MOUNT }]) => ({ image: IMAGE, root: ROOT, list: listing(rows) });

test("a polite detach by mount that works never looks at holders", () => {
  const { calls, run } = script({ [`hdiutil detach ${MOUNT}`]: { status: 0 } });
  expect(detachDiskImageGuardedV1(MOUNT, expected(), run)).toBe(true);
  expect(calls).toEqual([`hdiutil detach ${MOUNT}`]);
});
test("a busy image with an open writer is not forced", () => {
  const { calls, run } = script({ [`hdiutil detach ${MOUNT}`]: { status: 16 }, [`lsof -F pc +f -- ${MOUNT}`]: { status: 0, stdout: "p4242\ncrustc\n" } });
  expect(detachDiskImageGuardedV1(MOUNT, expected(), run)).toBe(false);
  expect(calls.some(call => call.includes("-force"))).toBe(false);
});
test("a busy image nobody holds (lsof answers 1: nothing found) is forced by its mount", () => {
  const { calls, run } = script({ [`hdiutil detach ${MOUNT}`]: { status: 16 }, [`lsof -F pc +f -- ${MOUNT}`]: { status: 1, stdout: "" }, [`hdiutil detach -force ${MOUNT}`]: { status: 0 } });
  expect(detachDiskImageGuardedV1(MOUNT, expected(), run)).toBe(true);
  expect(calls).toContain(`hdiutil detach -force ${MOUNT}`);
});
test("holders that cannot be read are not a licence to force", () => {
  expect(detachDiskImageGuardedV1(MOUNT, expected(), script({ [`hdiutil detach ${MOUNT}`]: { status: 16 }, [`lsof -F pc +f -- ${MOUNT}`]: { status: null, error: new Error("ENOENT") } }).run)).toBe(false);
  expect(detachDiskImageGuardedV1(MOUNT, expected(), script({ [`hdiutil detach ${MOUNT}`]: { status: 16 }, [`lsof -F pc +f -- ${MOUNT}`]: { status: 2 } }).run)).toBe(false);
});
test("a mount now backed by another image is never detached (the device number of an earlier listing may have been reused)", () => {
  const { calls, run } = script({});
  expect(detachDiskImageGuardedV1(MOUNT, expected([{ image: "/Users/x/.cache/semio/cas.sparsebundle", target: MOUNT }]), run)).toBe(false);
  expect(calls).toEqual([]);
});
test("a mount that is no longer listed is not detached", () => {
  const { calls, run } = script({});
  expect(detachDiskImageGuardedV1(MOUNT, expected([]), run)).toBe(false);
  expect(calls).toEqual([]);
});
test("a device path is never detached, listed or not", () => {
  const { calls, run } = script({});
  expect(detachDiskImageGuardedV1("/dev/disk22", { image: IMAGE, root: ROOT, list: listing([{ image: IMAGE, target: "/dev/disk22" }]) }, run)).toBe(false);
  expect(calls).toEqual([]);
});
test("a mount outside the sandbox root is never detached, even when its backing file lies inside it", () => {
  const { calls, run } = script({});
  for (const outside of ["/Volumes/cas", "/Users/x/.cache/b/l/m", "/sandbox/rootless/m", "/sandbox/root", "/sandbox/root/../other/m"]) expect(detachDiskImageGuardedV1(outside, expected([{ image: IMAGE, target: outside }]), run)).toBe(false);
  expect(calls).toEqual([]);
});
test("whatever the listing, every detach names a mount below the root whose listed backing file is the selected one", () => {
  const names = ["/sandbox/root/.cache/b/n/m", "/sandbox/root/a/m", "/Volumes/cas", "/dev/disk22", "/sandbox/rootx/m", "/Users/x/m"], images = [IMAGE, "/Users/x/cas.sparsebundle", "/sandbox/root/a/fixed.dmg"];
  for (let seed = 1; seed < 400; seed++) {
    let state = seed * 2654435761 % 4294967296;
    const next = (bound: number) => { state = (state * 1664525 + 1013904223) % 4294967296; return state % bound; };
    const rows = Array.from({ length: next(5) }, () => ({ image: images[next(images.length)]!, target: names[next(names.length)]! })), mount = names[next(names.length)]!;
    const { calls, run } = script({ [`hdiutil detach ${mount}`]: { status: 0 } });
    const done = detachDiskImageGuardedV1(mount, expected(rows), run);
    const legal = mount.startsWith(ROOT + "/") && rows.some(row => row.target === mount && row.image === IMAGE);
    expect(done, JSON.stringify({ rows, mount })).toBe(legal);
    expect(calls).toEqual(legal ? [`hdiutil detach ${mount}`] : []);
  }
});
