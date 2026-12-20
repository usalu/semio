import { execFile, spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const, guarded = schema.definitions.Protected.const, refusals = schema.definitions.Refusals.const, texts = schema.definitions.Texts.const;
const fill = (template: string, values: Readonly<Record<string, string | undefined>>): string => template.replace(/<([A-Za-z]+)>/gu, (whole, name: string) => values[name] ?? whole);
const wholeDevice = new RegExp(protocol.wholeDevicePattern, "u");

/** 📐️ The declared commands, the protected images and the refusals of the detach port (single source: the sibling schema document).
 * @see ./🧬️schema/🔣️.json */
export const IMAGE_DETACH_PROTOCOL_V1 = Object.freeze({ protocol, protected: guarded, refusals, texts });

/** 🧾️ Why a detach was refused or did not happen; every code has an English and a German line in the schema. */
export type ImageDetachReasonV1 = keyof typeof refusals;

/** 💿️ One attached image of the kernel listing: its backing file, its whole-disk devices (`/dev/disk30`, never a slice) and its mount points. */
export type ImageRowV1 = Readonly<{ image: string; devices: readonly string[]; mounts: readonly string[] }>;

/** 🔑️ The capability of the module that owns a protected volume (the CAS volume): the only value that lets the port detach a protected image. Issued by `issueProtectedImageOwnerV1`, whose callers a law test restricts to the modules the schema names. */
export type ProtectedImageOwnerV1 = Readonly<{ id: string }>;
const issued = new WeakSet<object>();

/** 🔑️ Issues the owner capability of a protected volume; only the modules the schema lists under `Protected[].modules` may call it (enforced by the law test `🧪️tests/🛡️law`).
 * @see ./🧬️schema/🔣️.json */
export function issueProtectedImageOwnerV1(id: string): ProtectedImageOwnerV1 {
  if (!guarded.some(row => row.owner === id)) throw new Error("Unknown protected image owner " + id);
  const owner = Object.freeze({ id });
  issued.add(owner);
  return owner;
}

/** 🛡️ What one detach asks for. `image` is the backing file the caller selected; `mount` names what to detach; `device` is accepted only with `deviceAttachedByCaller` (an attach the caller itself made moments ago) and is then reduced to its whole disk. `root` bounds the mount, `force` says whether a busy image may be forced (`never`, `unheld` only while no process holds a file, `always`, or `direct` to skip the polite attempt the caller already made). `check` throws to cancel before each step, `say` receives progress lines in English and German. */
export type ImageDetachRequestV1 = Readonly<{ image: string; mount?: string; device?: string; deviceAttachedByCaller?: boolean; root?: string; force?: "never" | "unheld" | "always" | "direct"; owner?: ProtectedImageOwnerV1; check?: () => void; say?: (line: string) => void }>;

/** 🧭️ The pure verdict of the listing against the request: detach this target (and the mounts whose holders matter), or refuse with a reason. */
export type ImageDetachVerdictV1 = Readonly<{ action: "detach"; target: string; mounts: readonly string[] } | { action: "refuse"; reason: ImageDetachReasonV1 }>;

/** 📋️ What a detach did: `detached`, whether it was `forced`, and otherwise the `reason`, the tool status and its message. */
export type ImageDetachResultV1 = Readonly<{ detached: boolean; forced: boolean; reason?: ImageDetachReasonV1; status?: number | null; message?: string }>;

/** 🧪️ A finished command: status (null when it never ran), its output and the failure text. */
export type ImageRunV1 = Readonly<{ status: number | null; stdout?: string; message?: string }>;

const protectedBy = (path: string, kind: "images" | "mounts", real: (path: string) => string) => {
  for (const candidate of new Set([path, real(path)])) {
    const parts = candidate.split("/").filter(Boolean), name = parts.pop() ?? "";
    const hit = guarded.find(row => row[kind].includes(name) && row.parent.every((part, index) => parts[parts.length - row.parent.length + index] === part));
    if (hit !== undefined) return hit;
  }
  return undefined;
};

/** 🛡️ Tells whether a backing image or a mount point is on the protected list (the CAS volume). Pure and language-agnostic. */
export const isProtectedDiskImageV1 = (path: string, real: (path: string) => string = realPathV1): boolean => protectedBy(path, "images", real) !== undefined || protectedBy(path, "mounts", real) !== undefined;

/** 🧭️ Decides, from one fresh listing alone, whether the request may detach: the expected image must not be protected (unless `owner` is its owner), the mount (or the whole device of an own attach) must still be listed, backed by exactly the expected image, below `root`, and neither it nor the image the listing shows may be protected. A reused device number, a mount that now belongs to another image and a device-only request without an own attach all refuse. Pure and language-agnostic: every implementation and the independent oracle answer the same table (`🧪️tests/🔣️.json`). */
export function planImageDetachV1(rows: readonly ImageRowV1[], request: Pick<ImageDetachRequestV1, "image" | "mount" | "device" | "deviceAttachedByCaller" | "root">, owner: string | undefined, real: (path: string) => string = path => path): ImageDetachVerdictV1 {
  const refuse = (reason: ImageDetachReasonV1): ImageDetachVerdictV1 => ({ action: "refuse", reason });
  const denied = (path: string, kind: "images" | "mounts") => { const hit = protectedBy(path, kind, real); return hit !== undefined && hit.owner !== owner; };
  const image = real(request.image);
  if (denied(request.image, "images")) return refuse("protected-image");
  if (request.mount === undefined && request.device === undefined) return refuse("no-target");
  let byMount: readonly ImageRowV1[] | undefined, byDevice: readonly ImageRowV1[] | undefined, whole = "";
  if (request.mount !== undefined) {
    if (!request.mount.startsWith("/") || request.mount.startsWith("/dev/")) return refuse("not-a-mount");
    const at = real(request.mount);
    if (request.root !== undefined && !at.startsWith(real(request.root).replace(/\/+$/u, "") + "/")) return refuse("outside-root");
    if (denied(at, "mounts")) return refuse("protected-mount");
    byMount = rows.filter(row => row.mounts.some(mount => real(mount) === at));
    if (byMount.length === 0) return refuse("unlisted");
  }
  if (request.device !== undefined) {
    const match = wholeDevice.exec(request.device);
    if (match === null) return refuse("not-a-device");
    whole = match[1]!;
    if (request.mount === undefined && request.deviceAttachedByCaller !== true) return refuse("device-not-own");
    byDevice = rows.filter(row => row.devices.includes(whole));
    if (byDevice.length === 0) return refuse("unlisted");
  }
  const listed = [...(byMount ?? byDevice ?? [])];
  if (listed.some(row => denied(row.image, "images"))) return refuse("protected-image");
  if (byMount !== undefined && byDevice !== undefined && (byMount.some(row => !byDevice.includes(row)) || byDevice.some(row => !byMount.includes(row)))) return refuse("device-reused");
  if (listed.some(row => real(row.image) !== image)) return refuse(byMount === undefined ? "device-reused" : "other-image");
  return { action: "detach", target: request.mount ?? whole, mounts: Object.freeze(listed.flatMap(row => [...row.mounts])) };
}

const decode = (text: string): string => text.replace(/&(lt|gt|amp|quot|apos);/gu, (_, name: string) => ({ lt: "<", gt: ">", amp: "&", quot: "\"", apos: "'" })[name]!);

/** 📄️ Reads an XML property list (`hdiutil info -plist`) into plain values: dictionaries, arrays, strings, numbers and booleans; dates and data stay text. The independent oracle is `plutil -convert json`. Pure and language-agnostic. See https://developer.apple.com/library/archive/documentation/Darwin/Reference/ManPages/man5/plist.5.html */
export function parseDiskImagePlistV1(text: string): unknown {
  const tokens = [...text.replace(/<\?[\s\S]*?\?>|<!DOCTYPE[^>]*>|<!--[\s\S]*?-->/gu, "").matchAll(/<(\/?)([A-Za-z]+)[^>]*?(\/?)>|([^<]+)/gu)].map(row => row[2] !== undefined ? { name: row[2], close: row[1] === "/", empty: row[3] === "/" } : { text: decode(row[4]!) });
  let at = 0;
  const value = (): unknown => {
    while (tokens[at] !== undefined && "text" in tokens[at]!) at++;
    const open = tokens[at++];
    if (open === undefined || !("name" in open) || open.close) throw new Error("Property list value expected");
    const { name } = open;
    if (name === "true" || name === "false") { if (!open.empty) at++; return name === "true"; }
    if (name === "dict" || name === "array") {
      const dict: Record<string, unknown> = {}, list: unknown[] = [];
      if (!open.empty) for (;;) {
        const next = tokens[at];
        if (next === undefined) throw new Error("Property list closes too early");
        if ("text" in next) { at++; continue; }
        if (next.close) { at++; break; }
        if (name === "array") { list.push(value()); continue; }
        if (next.name !== "key") throw new Error("Property list key expected");
        at++;
        const key = tokens[at] !== undefined && "text" in tokens[at]! ? (tokens[at++] as { text: string }).text : "";
        at++;
        dict[key] = value();
      }
      return name === "dict" ? dict : list;
    }
    let body = "";
    if (!open.empty) { if (tokens[at] !== undefined && "text" in tokens[at]!) body = (tokens[at++] as { text: string }).text; at++; }
    return name === "integer" || name === "real" ? Number(body) : body;
  };
  for (;;) { const first = tokens[at]; if (first !== undefined && "text" in first) at++; else break; }
  const open = tokens[at];
  if (open !== undefined && "name" in open && open.name === "plist") { at++; const result = value(); return result; }
  return value();
}

/** 🔎️ The whole-disk device of a `dev-entry` (`/dev/disk30s1` is `/dev/disk30`); other text is returned unchanged. */
export const wholeDiskOfV1 = (device: string): string => wholeDevice.exec(device)?.[1] ?? device;

/** 🧲️ Reads the output of `hdiutil info -plist` into rows, or `undefined` when it is no property list. */
export function diskImageRowsOfOutputV1(text: string, real: (path: string) => string = realPathV1): readonly ImageRowV1[] | undefined {
  try { return diskImageRowsOfInfoV1(parseDiskImagePlistV1(text), real); } catch { return undefined; }
}

/** 🧲️ Reduces the parsed `hdiutil info -plist` to rows; backing files are resolved through `real` so that a symbolic link or a case difference never hides an image. */
export function diskImageRowsOfInfoV1(document: unknown, real: (path: string) => string = realPathV1): readonly ImageRowV1[] {
  const images = (document as { images?: unknown } | null)?.images;
  if (!Array.isArray(images)) return [];
  return images.flatMap((row: Record<string, unknown>) => {
    const path = row["image-path"];
    if (typeof path !== "string" || path === "") return [];
    const entities = (Array.isArray(row["system-entities"]) ? row["system-entities"] : []) as Record<string, unknown>[];
    const devices = [...new Set(entities.flatMap(entity => typeof entity["dev-entry"] === "string" ? [wholeDiskOfV1(entity["dev-entry"])] : []))];
    const mounts = entities.flatMap(entity => typeof entity["mount-point"] === "string" ? [entity["mount-point"]] : []);
    return [Object.freeze({ image: real(path), devices: Object.freeze(devices), mounts: Object.freeze(mounts) })];
  });
}

/** 🔎️ Resolves a path through links, or lexically when it does not exist (a vanished mount). */
export function realPathV1(path: string): string { try { return realpathSync(path); } catch { return resolve(path); } }

/** 🔌️ The effects of a detach, synchronous: one command run. */
export type ImageDetachPortsV1 = Readonly<{ run(program: string, args: readonly string[]): ImageRunV1; list?(): readonly ImageRowV1[] | undefined }>;
/** 🔌️ The effects of a detach, asynchronous: one command run. */
export type ImageDetachAsyncPortsV1 = Readonly<{ run(program: string, args: readonly string[]): Promise<ImageRunV1>; list?(): Promise<readonly ImageRowV1[] | undefined> }>;

/** ⚙️ The system runner: one program with a closed argument list and a time bound. */
export const systemImageRunV1: ImageDetachPortsV1["run"] = (program, args) => {
  const ran = spawnSync(program, [...args], { encoding: "utf8", timeout: protocol.commandMilliseconds, maxBuffer: 1 << 26 });
  return { status: ran.status, stdout: ran.stdout ?? "", message: (ran.error?.message ?? ran.stderr ?? "").trim() };
};
/** ⚙️ The asynchronous system runner. */
export const systemImageRunAsyncV1: ImageDetachAsyncPortsV1["run"] = (program, args) => new Promise(done => {
  execFile(program, [...args], { encoding: "utf8", timeout: protocol.commandMilliseconds, maxBuffer: 1 << 26 }, (error, stdout, stderr) => done({ status: error === null ? 0 : typeof (error as { code?: unknown }).code === "number" ? (error as { code: number }).code : null, stdout: String(stdout ?? ""), message: (error === null ? String(stderr ?? "") : error.message).trim() }));
});

/** 🔁️ Lifts a runner that throws on failure and answers its output text (the native image runners) to a port runner: a failure keeps its message and the status named in `exited with status N`. */
export function imageRunOfThrowingV1(run: (program: string, args: readonly string[]) => Promise<unknown>): ImageDetachAsyncPortsV1["run"] {
  return async (program, args) => {
    try { const out = await run(program, args); return { status: 0, stdout: typeof out === "string" ? out : String((out as { stdout?: unknown } | null)?.stdout ?? "") }; }
    catch (error) { const message = error instanceof Error ? error.message : String(error); return { status: Number(/exited with status (\d+)/u.exec(message)?.[1] ?? 1), message }; }
  };
}

type Step = Readonly<{ op: "list" } | { op: "run"; program: string; args: readonly string[] } | { op: "holders"; mounts: readonly string[] }>;
const fillArguments = (template: readonly string[], values: Readonly<Record<string, string>>) => template.map(part => fill(part, values));
const holderCount = (ran: ImageRunV1): number => ran.status === 1 ? 0 : ran.status === 0 ? new Set((ran.stdout ?? "").split("\n").filter(line => /^p[0-9]+$/u.test(line))).size : -1;

function* detachSteps(request: ImageDetachRequestV1, real: (path: string) => string): Generator<Step, ImageDetachResultV1, unknown> {
  const owner = request.owner !== undefined && issued.has(request.owner) ? request.owner.id : undefined, force = request.force ?? "never";
  const verdictOf = function* (): Generator<Step, ImageDetachVerdictV1, unknown> {
    const rows = (yield { op: "list" }) as readonly ImageRowV1[] | undefined;
    return rows === undefined ? { action: "refuse", reason: "listing-failed" } : planImageDetachV1(rows, request, owner, real);
  };
  const say = (key: keyof typeof texts, target: string) => request.say?.(["en", "de"].map(language => fill(texts[key][language as "en" | "de"], { image: request.image, target })).join(" / "));
  let verdict = yield* verdictOf();
  if (verdict.action === "refuse") return { detached: false, forced: false, reason: verdict.reason };
  let failure: { status?: number | null; message?: string } = {};
  if (force !== "direct") {
    say("detaching", verdict.target);
    const polite = (yield { op: "run", program: protocol.program, args: fillArguments(protocol.politeArguments, { target: verdict.target }) }) as ImageRunV1;
    if (polite.status === 0) return { detached: true, forced: false };
    failure = { status: polite.status, message: polite.message };
    if (force === "never") return { detached: false, forced: false, reason: "busy", ...failure };
    if (force === "unheld") {
      const holders = (yield { op: "holders", mounts: verdict.mounts }) as number;
      if (holders !== 0) return { detached: false, forced: false, reason: holders < 0 ? "holders-unknown" : "holders", ...failure };
    }
    verdict = yield* verdictOf();
    if (verdict.action === "refuse") return { detached: false, forced: false, reason: verdict.reason, ...failure };
  }
  say("forcing", verdict.target);
  const ran = (yield { op: "run", program: protocol.program, args: fillArguments(protocol.forceArguments, { target: verdict.target }) }) as ImageRunV1;
  return ran.status === 0 ? { detached: true, forced: true } : { detached: false, forced: true, reason: "failed", status: ran.status, message: ran.message };
}

const holdersOf = (mounts: readonly string[], one: (mount: string) => ImageRunV1) => mounts.reduce((sum, mount) => { const count = holderCount(one(mount)); return sum < 0 || count < 0 ? -1 : sum + count; }, 0);

/** 🧱️ One row of the kernel mount table: the device that is mounted and where. */
export type MountRowV1 = Readonly<{ device: string; mount: string }>;

/** 🧾️ Reads the output of `mount` (`/dev/disk5s3 on /private/tmp/x (apfs, local)`) into rows. Pure and language-agnostic. */
export function parseMountTableV1(text: string, real: (path: string) => string = path => path): readonly MountRowV1[] {
  const pattern = new RegExp(protocol.mountTablePattern, "u");
  return text.split("\n").flatMap(line => { const match = pattern.exec(line); return match === null ? [] : [Object.freeze({ device: match[1]!, mount: real(match[2]!) })]; });
}

/** 🛡️ What an unmount of one volume asks for: the `mount` point the caller itself mounted, optionally the `device` it expects there, the `root` it must lie below, and whether a busy volume may be forced after a polite refusal. The volume unmount (`diskutil unmount`) is the sibling of the image detach for volumes inside an image's container; it never detaches an image. */
export type VolumeUnmountRequestV1 = Readonly<{ mount: string; device?: string; root?: string; force?: boolean; direct?: boolean; byDevice?: boolean; owner?: ProtectedImageOwnerV1; check?: () => void }>;

/** 🧭️ Decides from one fresh mount table whether the unmount may run: the mount must be absolute, below `root`, not a protected mount (unless `owner` owns it), still mounted, and, when a device is named, still mounted from that device. Pure and language-agnostic. */
export function planVolumeUnmountV1(table: readonly MountRowV1[], request: Pick<VolumeUnmountRequestV1, "mount" | "device" | "root" | "byDevice">, owner: string | undefined, real: (path: string) => string = path => path): Readonly<{ action: "unmount"; target: string } | { action: "refuse"; reason: ImageDetachReasonV1 }> {
  const refuse = (reason: ImageDetachReasonV1) => ({ action: "refuse", reason }) as const;
  if (!request.mount.startsWith("/") || request.mount.startsWith("/dev/")) return refuse("not-a-mount");
  const at = real(request.mount), hit = protectedBy(at, "mounts", real);
  if (request.root !== undefined && !at.startsWith(real(request.root).replace(/\/+$/u, "") + "/")) return refuse("outside-root");
  if (hit !== undefined && hit.owner !== owner) return refuse("protected-mount");
  const rows = table.filter(row => real(row.mount) === at);
  if (rows.length === 0) return refuse("unlisted");
  if (request.device !== undefined && rows.some(row => row.device !== request.device)) return refuse("device-reused");
  return { action: "unmount", target: request.byDevice === true && request.device !== undefined ? request.device.replace(/^\/dev\//u, "") : request.mount };
}

function* unmountSteps(request: VolumeUnmountRequestV1, real: (path: string) => string): Generator<{ op: "table" } | { op: "run"; program: string; args: readonly string[] }, ImageDetachResultV1, unknown> {
  const owner = request.owner !== undefined && issued.has(request.owner) ? request.owner.id : undefined;
  const verdictOf = function* (): Generator<{ op: "table" }, ReturnType<typeof planVolumeUnmountV1>, unknown> {
    const table = (yield { op: "table" }) as readonly MountRowV1[] | undefined;
    return table === undefined ? ({ action: "refuse", reason: "listing-failed" } as const) : planVolumeUnmountV1(table, request, owner, real);
  };
  let verdict = yield* verdictOf();
  if (verdict.action === "refuse") return { detached: false, forced: false, reason: verdict.reason };
  let failure: { status?: number | null; message?: string } = {};
  if (request.direct !== true) {
    const polite = (yield { op: "run", program: protocol.unmountProgram, args: fillArguments(protocol.unmountArguments, { target: verdict.target }) }) as ImageRunV1;
    if (polite.status === 0) return { detached: true, forced: false };
    failure = { status: polite.status, message: polite.message };
    if (request.force !== true) return { detached: false, forced: false, reason: "busy", ...failure };
    verdict = yield* verdictOf();
    if (verdict.action === "refuse") return { detached: false, forced: false, reason: verdict.reason, ...failure };
  }
  const ran = (yield { op: "run", program: protocol.unmountProgram, args: fillArguments(protocol.forceUnmountArguments, { target: verdict.target }) }) as ImageRunV1;
  return ran.status === 0 ? { detached: true, forced: true } : { detached: false, forced: true, reason: "failed", status: ran.status, message: ran.message };
}

/** 🛡️ Unmounts one volume the caller mounted itself (never an image): re-reads the mount table before the polite and before the forced `diskutil unmount`, and refuses a mount that vanished, moved to another device, lies outside `root` or is protected. See https://ss64.com/mac/diskutil.html */
export function unmountVolumeV1(request: VolumeUnmountRequestV1, ports: ImageDetachPortsV1 = { run: systemImageRunV1 }, real: (path: string) => string = realPathV1): ImageDetachResultV1 {
  const steps = unmountSteps(request, real);
  let answer: unknown;
  for (;;) {
    const next = steps.next(answer);
    if (next.done) return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "table") { const ran = ports.run(protocol.mountProgram, []); answer = ran.status === 0 ? parseMountTableV1(ran.stdout ?? "", real) : undefined; }
    else answer = ports.run(step.program, step.args);
  }
}

/** 🛡️ The asynchronous twin of `unmountVolumeV1`. */
export async function unmountVolumeAsyncV1(request: VolumeUnmountRequestV1, ports: ImageDetachAsyncPortsV1 = { run: systemImageRunAsyncV1 }, real: (path: string) => string = realPathV1): Promise<ImageDetachResultV1> {
  const steps = unmountSteps(request, real);
  let answer: unknown;
  for (;;) {
    const next = steps.next(answer);
    if (next.done) return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "table") { const ran = await ports.run(protocol.mountProgram, []); answer = ran.status === 0 ? parseMountTableV1(ran.stdout ?? "", real) : undefined; }
    else answer = await ports.run(step.program, step.args);
  }
}

/** 🛡️ The one synchronous way to detach a disk image: reads the kernel listing right before each polite and each forced detach, refuses unless the mount (or the own attach's device) still maps to exactly `request.image`, never touches a protected image without the owner capability, and forces only as `force` allows (`unheld`: no process holds a file). See https://ss64.com/mac/hdiutil.html */
export function detachDiskImageV1(request: ImageDetachRequestV1, ports: ImageDetachPortsV1 = { run: systemImageRunV1 }, real: (path: string) => string = realPathV1): ImageDetachResultV1 {
  const steps = detachSteps(request, real);
  let answer: unknown;
  for (;;) {
    const next = steps.next(answer);
    if (next.done) return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "list") { if (ports.list !== undefined) answer = ports.list(); else { const ran = ports.run(protocol.program, protocol.listArguments); answer = ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined; } }
    else if (step.op === "run") answer = ports.run(step.program, step.args);
    else answer = holdersOf(step.mounts, mount => ports.run(protocol.holderProgram, fillArguments(protocol.holderArguments, { mount })));
  }
}

/** 🛡️ The asynchronous twin of `detachDiskImageV1`, for callers that run their commands through an owned, cancellable runner. */
export async function detachDiskImageAsyncV1(request: ImageDetachRequestV1, ports: ImageDetachAsyncPortsV1 = { run: systemImageRunAsyncV1 }, real: (path: string) => string = realPathV1): Promise<ImageDetachResultV1> {
  const steps = detachSteps(request, real);
  let answer: unknown;
  for (;;) {
    const next = steps.next(answer);
    if (next.done) return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "list") { if (ports.list !== undefined) answer = await ports.list(); else { const ran = await ports.run(protocol.program, protocol.listArguments); answer = ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined; } }
    else if (step.op === "run") answer = await ports.run(step.program, step.args);
    else { let sum = 0; for (const mount of step.mounts) { const count = holderCount(await ports.run(protocol.holderProgram, fillArguments(protocol.holderArguments, { mount }))); sum = sum < 0 || count < 0 ? -1 : sum + count; } answer = sum; }
  }
}

/** 📋️ Lists the attached images through the port: the rows of `hdiutil info -plist`, or `undefined` when the listing failed. */
export function listDiskImagesV1(ports: ImageDetachPortsV1 = { run: systemImageRunV1 }, real: (path: string) => string = realPathV1): readonly ImageRowV1[] | undefined {
  if (process.platform !== "darwin") return [];
  const ran = ports.run(protocol.program, protocol.listArguments);
  return ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
}

/** 📋️ The asynchronous twin of `listDiskImagesV1`. */
export async function listDiskImagesAsyncV1(ports: ImageDetachAsyncPortsV1 = { run: systemImageRunAsyncV1 }, real: (path: string) => string = realPathV1): Promise<readonly ImageRowV1[] | undefined> {
  if (process.platform !== "darwin") return [];
  const ran = await ports.run(protocol.program, protocol.listArguments);
  return ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
}

/** 📣️ The bilingual line of a refusal (`English / Deutsch`) with the request's values filled in. */
export function imageDetachRefusalTextV1(reason: ImageDetachReasonV1, values: Readonly<Record<string, string | undefined>> = {}): string {
  return (["en", "de"] as const).map(language => fill(refusals[reason][language], values)).join(" / ");
}

/** 🚧️ Throws when a detach did not happen: a tool failure keeps its own message (so a busy retry still reads `exited with status 16`), a refusal throws its bilingual line. */
export function requireImageDetachedV1(result: ImageDetachResultV1, request: Pick<ImageDetachRequestV1, "image" | "mount" | "device" | "root">): void {
  if (result.detached) return;
  const text = imageDetachRefusalTextV1(result.reason ?? "failed", { image: request.image, mount: request.mount, device: request.device, root: request.root });
  throw new Error(result.status !== undefined && result.message ? result.message : text);
}

/** 🛡️ For a caller whose command runner must stay its own (a sealed, accounted spawn): re-reads the listing right now and answers the polite detach arguments of the one device, or throws the bilingual refusal when that device no longer maps to exactly `image` (a reused device number, a protected image). The caller runs the arguments immediately and only them.
 * @see ./🧬️schema/🔣️.json */
export async function guardedImageDetachArgumentsV1(request: Readonly<{ image: string; device: string; force?: boolean }>, ports: ImageDetachAsyncPortsV1): Promise<readonly string[]> {
  const rows = await listDiskImagesAsyncV1(ports), full = { image: request.image, device: request.device, deviceAttachedByCaller: true } as const;
  const verdict = rows === undefined ? ({ action: "refuse", reason: "listing-failed" } as const) : planImageDetachV1(rows, full, undefined, realPathV1);
  if (verdict.action !== "detach") throw new Error(imageDetachRefusalTextV1(verdict.reason, { image: request.image, device: request.device }));
  return fillArguments(request.force === true ? protocol.forceArguments : protocol.politeArguments, { target: verdict.target });
}

/** ⏳️ Whether a failed detach said the image is only busy, so waiting `busyPauseMilliseconds` and trying again (up to `busyAttempts` times, then forcing) is the port's policy. Pure.
 * @see ./🧬️schema/🔣️.json */
export const isBusyDetachFailureV1 = (text: string): boolean => new RegExp(protocol.busyPattern, "u").test(text);

/** 🛂️ Detaches an unmounted image only after private owner verification and two fresh exact listings; this does not issue ownership. */
export async function detachUnmountedDiskImageAsyncV1(request:Readonly<{image:string;device:string;verify:()=>Promise<void>;check?:()=>void}>,ports:ImageDetachAsyncPortsV1,real:(path:string)=>string=realPathV1):Promise<ImageDetachResultV1>{
 const refused=(reason:ImageDetachReasonV1):ImageDetachResultV1=>({detached:false,forced:false,reason});
 if(isProtectedDiskImageV1(request.image,real))return refused("protected-image");
 if(!/^\/dev\/disk[0-9]+$/u.test(request.device))return refused("not-a-device");
 const list=async()=>{if(ports.list)return ports.list();const ran=await ports.run(protocol.program,protocol.listArguments);return ran.status===0?diskImageRowsOfOutputV1(ran.stdout??"",real):undefined;};
 const inspect=(rows:readonly ImageRowV1[]|undefined):ImageDetachReasonV1|undefined=>{if(rows===undefined)return "listing-failed";const image=real(request.image),matches=rows.filter(row=>real(row.image)===image);if(matches.length!==1)return "unlisted";const row=matches[0]!;if(isProtectedDiskImageV1(row.image,real))return "protected-image";if(row.mounts.length!==0)return "busy";if(!row.devices.includes(request.device))return "unlisted";if(rows.some(other=>other!==row&&other.devices.includes(request.device)))return "device-reused";return undefined;};
 for(let pass=0;pass<2;pass++){request.check?.();await request.verify();request.check?.();const reason=inspect(await list());if(reason!==undefined)return refused(reason);}
 request.check?.();const result=await ports.run(protocol.program,fillArguments(protocol.politeArguments,{target:request.device}));return result.status===0?{detached:true,forced:false}:{detached:false,forced:false,reason:"failed",status:result.status,message:result.message};
}
