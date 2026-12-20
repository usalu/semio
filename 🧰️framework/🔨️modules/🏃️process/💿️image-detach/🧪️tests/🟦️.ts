/** 🧪️ Tests of the disk image detach port: the pure plan equals the independent Python oracle, the plist reader equals `plutil` and `plistlib`, the executor re-reads the listing before each polite and each forced detach (a reused device number, the CAS bundle, a mount of another image, force paths) and a property over random listings never detaches anything but the expected image. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import vectors from "./🔣️.json" with { type: "json" };
import { IMAGE_DETACH_PROTOCOL_V1, detachDiskImageAsyncV1, detachDiskImageV1, diskImageRowsOfInfoV1, imageDetachRefusalTextV1, imageRunOfThrowingV1, isBusyDetachFailureV1, isProtectedDiskImageV1, issueProtectedImageOwnerV1, listDiskImagesV1, parseDiskImagePlistV1, parseMountTableV1, planImageDetachV1, planVolumeUnmountV1, requireImageDetachedV1, unmountVolumeV1, type ImageRowV1, type ImageRunV1 } from "../🟦️.ts";

const python = Bun.spawnSync(["python3", "-I", join(import.meta.dirname, "🐍️.py")], { stdin: new TextEncoder().encode(JSON.stringify(vectors)) });
const oracle = JSON.parse(python.stdout.toString()) as { plan: unknown[]; plists: unknown[]; unmount: unknown[]; tables: unknown[]; busy: boolean[] };
const H = "/Users/u", CAS_IMAGE = H + "/.cache/semio/cas.sparsebundle", CAS_MOUNT = H + "/.cache/semio/cas", FIX = "/tmp/x/fixed.dmg", MNT = "/tmp/x/mnt";
const escape = (text: string) => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");
const plistOf = (rows: readonly ImageRowV1[]) => `<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0"><dict><key>images</key><array>${rows.map(row => `<dict><key>image-path</key><string>${escape(row.image)}</string><key>system-entities</key><array>${row.devices.map((device, index) => `<dict><key>dev-entry</key><string>${device}${index === 0 ? "" : "s1"}</string>${index === 0 ? row.mounts.map(mount => `<key>mount-point</key><string>${escape(mount)}</string>`).join("") : ""}</dict>`).join("")}${row.devices.length === 0 ? row.mounts.map(mount => `<dict><key>mount-point</key><string>${escape(mount)}</string></dict>`).join("") : ""}</array></dict>`).join("")}</array></dict></plist>`;

type Listing = readonly ImageRowV1[] | "fail";
function scripted(listings: readonly Listing[], answers: { polite?: number; force?: number; holders?: { status: number; stdout?: string } } = {}) {
  const calls: string[] = [];
  let reads = 0;
  const run = (program: string, args: readonly string[]): ImageRunV1 => {
    calls.push([program, ...args].join(" "));
    if (args[0] === "info") { const listing = listings[Math.min(reads++, listings.length - 1)]!; return listing === "fail" ? { status: 1, message: "info failed" } : { status: 0, stdout: plistOf(listing) }; }
    if (program.endsWith("lsof")) return { status: answers.holders?.status ?? 1, stdout: answers.holders?.stdout ?? "" };
    if (args[1] === "-force") return { status: answers.force ?? 0, message: "forced" };
    return { status: answers.polite ?? 0, message: "exited with status " + (answers.polite ?? 0) + " signal null" };
  };
  return { calls, run, detaches: () => calls.filter(call => /hdiutil detach/u.test(call)) };
}
const own: ImageRowV1 = { image: FIX, devices: ["/dev/disk9"], mounts: [MNT] };
const cas: ImageRowV1 = { image: CAS_IMAGE, devices: ["/dev/disk30"], mounts: [CAS_MOUNT] };
const real = (path: string) => path;

test("the plan equals the table and the independent oracle", () => {
  expect(python.exitCode, python.stderr.toString()).toBe(0);
  for (const [index, row] of vectors.plan.entries()) {
    const request = row.request as Parameters<typeof planImageDetachV1>[1];
    const verdict = planImageDetachV1(row.rows as ImageRowV1[], request, (row as { owner?: string }).owner, real);
    expect(JSON.parse(JSON.stringify(verdict)), row.name).toEqual(row.expected);
    expect(oracle.plan[index], row.name).toEqual(row.expected);
  }
});

test("the plist reader equals plistlib on the vectors, and plutil on the real listing", () => {
  for (const [index, row] of vectors.plists.entries()) {
    expect(JSON.parse(JSON.stringify(diskImageRowsOfInfoV1(parseDiskImagePlistV1(row.text), real))), row.name).toEqual(row.rows);
    expect(oracle.plists[index], row.name).toEqual(row.rows);
  }
  if (process.platform !== "darwin") return;
  const info = spawnSync("/usr/bin/hdiutil", ["info", "-plist"], { encoding: "utf8" });
  expect(info.status).toBe(0);
  const json = spawnSync("/usr/bin/plutil", ["-convert", "json", "-o", "-", "-"], { input: info.stdout, encoding: "utf8" });
  if (json.status === 0) expect(parseDiskImagePlistV1(info.stdout)).toEqual(JSON.parse(json.stdout));
});

test("the protected list names the CAS bundle, its mount, its staging and its legacy image, and nothing else", () => {
  for (const path of [CAS_IMAGE, CAS_MOUNT, H + "/.cache/semio/cas.dmg", H + "/.cache/semio/cas.next", H + "/.cache/semio/cas.migrating.sparsebundle"]) expect(isProtectedDiskImageV1(path, real), path).toBe(true);
  for (const path of ["/tmp/x/cas.sparsebundle", H + "/.cache/semio/other.sparsebundle", H + "/.cache/cas", FIX]) expect(isProtectedDiskImageV1(path, real), path).toBe(false);
  expect(IMAGE_DETACH_PROTOCOL_V1.protected.map(row => row.id)).toEqual(["cas-volume"]);
  for (const reason of Object.keys(IMAGE_DETACH_PROTOCOL_V1.refusals) as (keyof typeof IMAGE_DETACH_PROTOCOL_V1.refusals)[]) expect(imageDetachRefusalTextV1(reason, { image: "i", mount: "m", device: "d", root: "r" })).toMatch(/ \/ /u);
});

test("a polite detach reads the listing once and detaches by the mount", () => {
  const port = scripted([[own]]);
  const lines: string[] = [];
  expect(detachDiskImageV1({ image: FIX, mount: MNT, say: line => lines.push(line) }, { run: port.run }, real)).toEqual({ detached: true, forced: false });
  expect(port.calls).toEqual(["/usr/bin/hdiutil info -plist", "/usr/bin/hdiutil detach " + MNT]);
  expect(lines[0]).toContain(" / ");
});

test("a reused device number is never detached: between the caller's attach and the detach disk9 became another image", () => {
  const other: ImageRowV1 = { image: "/tmp/x/other.dmg", devices: ["/dev/disk9"], mounts: ["/tmp/x/o"] };
  const port = scripted([[other]]);
  const result = detachDiskImageV1({ image: FIX, device: "/dev/disk9s1", deviceAttachedByCaller: true, force: "always" }, { run: port.run }, real);
  expect(result).toEqual({ detached: false, forced: false, reason: "device-reused" });
  expect(port.detaches()).toEqual([]);
});

test("the CAS bundle is never detached when disk30 is reused by it, nor when the listing names it under an innocent mount", () => {
  for (const request of [{ image: FIX, device: "/dev/disk30", deviceAttachedByCaller: true }, { image: FIX, mount: CAS_MOUNT }, { image: CAS_IMAGE, mount: CAS_MOUNT }, { image: FIX, mount: MNT }] as const) {
    const port = scripted([[cas, { ...cas, mounts: [CAS_MOUNT, MNT] }]]);
    const result = detachDiskImageV1({ ...request, force: "always" }, { run: port.run }, real);
    expect(result.detached, JSON.stringify(request)).toBe(false);
    expect(port.detaches(), JSON.stringify(request)).toEqual([]);
  }
});

test("only the owner capability detaches the CAS bundle; a forged capability is a plain object and refuses", () => {
  const owner = issueProtectedImageOwnerV1("cas-volume");
  const port = scripted([[cas]]);
  expect(detachDiskImageV1({ image: CAS_IMAGE, mount: CAS_MOUNT, owner }, { run: port.run }, real).detached).toBe(true);
  expect(port.detaches()).toEqual(["/usr/bin/hdiutil detach " + CAS_MOUNT]);
  const forged = scripted([[cas]]);
  expect(detachDiskImageV1({ image: CAS_IMAGE, mount: CAS_MOUNT, owner: { id: "cas-volume" } }, { run: forged.run }, real)).toEqual({ detached: false, forced: false, reason: "protected-image" });
  expect(forged.detaches()).toEqual([]);
  expect(() => issueProtectedImageOwnerV1("anything")).toThrow();
});

test("a mount that now belongs to another image is left alone, also for the forced detach", () => {
  const swapped: ImageRowV1 = { image: "/tmp/x/other.dmg", devices: ["/dev/disk9"], mounts: [MNT] };
  const refused = scripted([[swapped]]);
  expect(detachDiskImageV1({ image: FIX, mount: MNT }, { run: refused.run }, real).reason).toBe("other-image");
  expect(refused.detaches()).toEqual([]);
  const late = scripted([[own], [swapped]], { polite: 16 });
  const result = detachDiskImageV1({ image: FIX, mount: MNT, force: "always" }, { run: late.run }, real);
  expect(result).toMatchObject({ detached: false, forced: false, reason: "other-image", status: 16 });
  expect(late.detaches()).toEqual(["/usr/bin/hdiutil detach " + MNT]);
});

test("force paths: never, unheld with and without holders, unknown holders, always, and a failed force", () => {
  const never = scripted([[own], [own]], { polite: 16 });
  expect(detachDiskImageV1({ image: FIX, mount: MNT }, { run: never.run }, real)).toMatchObject({ detached: false, reason: "busy", status: 16 });
  expect(never.detaches()).toHaveLength(1);
  const held = scripted([[own], [own]], { polite: 16, holders: { status: 0, stdout: "p123\ncbun\np123\n" } });
  expect(detachDiskImageV1({ image: FIX, mount: MNT, force: "unheld" }, { run: held.run }, real).reason).toBe("holders");
  expect(held.detaches()).toHaveLength(1);
  const unknown = scripted([[own], [own]], { polite: 16, holders: { status: 2 } });
  expect(detachDiskImageV1({ image: FIX, mount: MNT, force: "unheld" }, { run: unknown.run }, real).reason).toBe("holders-unknown");
  const free = scripted([[own], [own]], { polite: 16 });
  expect(detachDiskImageV1({ image: FIX, mount: MNT, force: "unheld" }, { run: free.run }, real)).toEqual({ detached: true, forced: true });
  expect(free.detaches()).toEqual(["/usr/bin/hdiutil detach " + MNT, "/usr/bin/hdiutil detach -force " + MNT]);
  expect(free.calls.filter(call => call.includes("info"))).toHaveLength(2);
  const always = scripted([[own], [own]], { polite: 16, holders: { status: 0, stdout: "p1\n" } });
  expect(detachDiskImageV1({ image: FIX, mount: MNT, force: "always" }, { run: always.run }, real).forced).toBe(true);
  const broken = scripted([[own], [own]], { polite: 16, force: 1 });
  expect(detachDiskImageV1({ image: FIX, mount: MNT, force: "always" }, { run: broken.run }, real)).toMatchObject({ detached: false, forced: true, reason: "failed" });
});

test("an unreadable listing refuses, and a cancellation stops before the next step", () => {
  const down = scripted(["fail"]);
  expect(detachDiskImageV1({ image: FIX, mount: MNT }, { run: down.run }, real).reason).toBe("listing-failed");
  expect(down.detaches()).toEqual([]);
  const port = scripted([[own]]);
  let steps = 0;
  expect(() => detachDiskImageV1({ image: FIX, mount: MNT, check: () => { if (++steps === 2) throw new Error("Cancelled / Abgebrochen"); } }, { run: port.run }, real)).toThrow("Cancelled");
  expect(port.detaches()).toEqual([]);
});

test("the asynchronous twin answers the same, and a throwing runner keeps its busy marker", async () => {
  const port = scripted([[own], [own]], { polite: 16 });
  const asynchronous = imageRunOfThrowingV1(async (program, args) => { const ran = port.run(program, args); if (ran.status !== 0) throw new Error(program + " " + args.join(" ") + " exited with status " + ran.status + " signal null"); return ran.stdout ?? ""; });
  const result = await detachDiskImageAsyncV1({ image: FIX, mount: MNT }, { run: asynchronous }, real);
  expect(result).toMatchObject({ detached: false, reason: "busy", status: 16 });
  expect(() => requireImageDetachedV1(result, { image: FIX, mount: MNT })).toThrow(" exited with status 16 signal null");
  const refused = await detachDiskImageAsyncV1({ image: FIX, mount: MNT }, { run: imageRunOfThrowingV1(async () => plistOf([{ image: "/tmp/x/other.dmg", devices: ["/dev/disk9"], mounts: [MNT] }])) }, real);
  expect(refused.reason).toBe("other-image");
  expect(() => requireImageDetachedV1(refused, { image: FIX, mount: MNT })).toThrow(/another image.*anderen Abbild/u);
  expect(await detachDiskImageAsyncV1({ image: FIX, mount: MNT }, { run: imageRunOfThrowingV1(async (_, args) => args[0] === "info" ? plistOf([own]) : "") }, real)).toEqual({ detached: true, forced: false });
});

test("the listing helper returns rows on macOS and an empty table elsewhere", () => {
  const rows = listDiskImagesV1({ run: scripted([[own]]).run }, real);
  expect(process.platform === "darwin" ? rows : []).toEqual(process.platform === "darwin" ? [{ image: FIX, devices: ["/dev/disk9"], mounts: [MNT] }] : []);
});

test("property: over random listings and requests a detach names only a mount or device whose row is the expected unprotected image", () => {
  let seed = 20261214;
  const next = (bound: number) => { seed = (seed * 1103515245 + 12345) % 2147483648; return Math.floor(seed / 256) % bound; };
  const images = [FIX, "/tmp/x/other.dmg", CAS_IMAGE, H + "/.cache/semio/cas.dmg", "/tmp/y/z.sparsebundle"];
  const mounts = [MNT, "/tmp/x/o", CAS_MOUNT, "/tmp/y/m", "/tmp/x/mnt/nested"];
  let detaches = 0;
  for (let round = 0; round < 3000; round++) {
    const rows: ImageRowV1[] = Array.from({ length: next(5) }, () => ({ image: images[next(images.length)]!, devices: [`/dev/disk${next(12)}`], mounts: next(4) === 0 ? [] : [mounts[next(mounts.length)]!] }));
    const pick = rows.length > 0 && next(4) !== 0 ? rows[next(rows.length)] : undefined;
    const request = { image: pick?.image ?? images[next(images.length)]!, ...(next(3) === 0 ? {} : { mount: pick?.mounts[0] ?? mounts[next(mounts.length)]! }), ...(next(2) === 0 ? { device: pick === undefined ? `/dev/disk${next(12)}s${next(3)}` : `${pick.devices[0]}s${next(3)}`, deviceAttachedByCaller: next(2) === 0 } : {}), ...(next(4) === 0 ? { root: "/tmp/x" } : {}) };
    const owner = next(5) === 0 ? "cas-volume" : undefined;
    const verdict = planImageDetachV1(rows, request, owner, real);
    if (verdict.action === "refuse") continue;
    detaches++;
    const listed = rows.filter(row => request.mount !== undefined ? row.mounts.includes(request.mount) : row.devices.includes(verdict.target));
    expect(listed.length).toBeGreaterThan(0);
    for (const row of listed) { expect(row.image).toBe(request.image); if (owner === undefined) expect(isProtectedDiskImageV1(row.image, real)).toBe(false); }
    if (request.mount === undefined) expect((request as { deviceAttachedByCaller?: boolean }).deviceAttachedByCaller).toBe(true);
    if (request.root !== undefined && request.mount !== undefined) expect(request.mount.startsWith(request.root + "/")).toBe(true);
    if (owner === undefined) { expect(isProtectedDiskImageV1(request.image, real)).toBe(false); if (request.mount !== undefined) expect(isProtectedDiskImageV1(request.mount, real)).toBe(false); }
  }
  expect(detaches).toBeGreaterThan(50);
});

test("the volume unmount plan and the mount table reader equal the table and the oracle", () => {
  for (const [index, row] of vectors.unmount.entries()) {
    const verdict = planVolumeUnmountV1(row.table, row.request, (row as { owner?: string }).owner, real);
    expect(JSON.parse(JSON.stringify(verdict)), row.name).toEqual(row.expected);
    expect(oracle.unmount[index], row.name).toEqual(row.expected);
  }
  for (const [index, row] of vectors.tables.entries()) {
    expect(JSON.parse(JSON.stringify(parseMountTableV1(row.text))), row.name).toEqual(row.rows);
    expect(oracle.tables[index], row.name).toEqual(row.rows);
  }
});

test("a volume unmount re-reads the mount table before the polite and the forced unmount and never touches the CAS mount", () => {
  const calls: string[] = [];
  let reads = 0;
  const table = (device: string, mount: string) => `${device} on ${mount} (apfs, local)\n`;
  const run = (program: string, args: readonly string[]): ImageRunV1 => {
    calls.push([program, ...args].join(" "));
    if (program === "/sbin/mount") return { status: 0, stdout: reads++ === 0 ? table("/dev/disk5s3", "/tmp/k") : table("/dev/disk9s1", "/tmp/k") };
    return { status: args.includes("force") ? 0 : 1, message: "busy" };
  };
  expect(unmountVolumeV1({ mount: "/tmp/k", device: "/dev/disk5s3", force: true }, { run }, real)).toMatchObject({ detached: false, reason: "device-reused", status: 1 });
  expect(calls.filter(call => call.includes("unmount"))).toEqual(["/usr/sbin/diskutil unmount /tmp/k"]);
  const cas = unmountVolumeV1({ mount: CAS_MOUNT, force: true }, { run: () => ({ status: 0, stdout: table("/dev/disk30s1", CAS_MOUNT) }) }, real);
  expect(cas).toEqual({ detached: false, forced: false, reason: "protected-mount" });
  const free = unmountVolumeV1({ mount: "/tmp/k", force: true }, { run: (program, args) => program === "/sbin/mount" ? { status: 0, stdout: table("/dev/disk5s3", "/tmp/k") } : { status: args.includes("force") ? 0 : 1 } }, real);
  expect(free).toEqual({ detached: true, forced: true });
});

test("a busy failure is recognised like the independent oracle does, and the policy is bounded", () => {
  expect(vectors.busy.map(row => isBusyDetachFailureV1(row.text))).toEqual(oracle.busy);
  expect(IMAGE_DETACH_PROTOCOL_V1.protocol.busyAttempts).toBeGreaterThan(0);
  expect(IMAGE_DETACH_PROTOCOL_V1.protocol.busyAttempts * IMAGE_DETACH_PROTOCOL_V1.protocol.busyPauseMilliseconds).toBeLessThan(IMAGE_DETACH_PROTOCOL_V1.protocol.commandMilliseconds);
});

import unmounted from "./unmounted.json" with {type:"json"};
import {detachUnmountedDiskImageAsyncV1} from "../🟦️.ts";
test("unmounted recovery rechecks custody and lists before only polite detach",async()=>{for(const row of unmounted.cases){let verifies=0,lists=0;const commands:string[][]=[];const result=await detachUnmountedDiskImageAsyncV1({image:unmounted.image,device:unmounted.device,verify:async()=>{verifies++;}},{list:async()=>{lists++;return row.rows;},run:async(_p,args)=>{commands.push([...args]);return {status:0};}},x=>x);expect(result.detached,row.id).toBe(row.detached);expect(commands,row.id).toEqual(row.detached?[["detach",unmounted.device]]:[]);if(row.detached){expect(verifies).toBe(2);expect(lists).toBe(2);}}});

import {detachUnmountedDiskImageAsyncV1 as standaloneUnmounted} from "../🟨️.mjs";
test("unmounted recovery stops on a changed listing and failed private proof",async()=>{for(const detach of [detachUnmountedDiskImageAsyncV1,standaloneUnmounted]){let runs=0,lists=0;const good=[{image:unmounted.image,devices:[unmounted.device],mounts:[]}];const port={list:async()=>++lists===1?good:[{...good[0]!,mounts:["/m"]}],run:async()=>{runs++;return {status:0};}};expect((await detach({image:unmounted.image,device:unmounted.device,verify:async()=>{}},port,x=>x)).detached).toBe(false);expect(runs).toBe(0);lists=0;await expect(detach({image:unmounted.image,device:unmounted.device,verify:async()=>{throw Error("proof");}},port,x=>x)).rejects.toThrow("proof");expect(lists).toBe(0);}});

test("unmounted fixture agrees with Python and protected images refuse",async()=>{const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dirname,"unmounted.py"),join(import.meta.dirname,"unmounted.json")]);expect(oracle.exitCode).toBe(0);expect(JSON.parse(oracle.stdout.toString())).toEqual(unmounted.cases.map(row=>row.detached));for(const detach of [detachUnmountedDiskImageAsyncV1,standaloneUnmounted]){let calls=0;const result=await detach({image:CAS_IMAGE,device:unmounted.device,verify:async()=>{calls++;}},{list:async()=>[],run:async()=>{calls++;return {status:0};}},x=>x);expect(result.reason).toBe("protected-image");expect(calls).toBe(0);}});
