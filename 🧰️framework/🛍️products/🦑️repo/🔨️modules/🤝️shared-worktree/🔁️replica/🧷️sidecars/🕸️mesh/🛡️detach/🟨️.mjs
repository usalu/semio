/* 🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts */
import { execFile, spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { resolve } from "node:path";
/* 🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧬️schema/🔣️.json */
var __️_default = {
  $schema: "http://json-schema.org/draft-07/schema#",
  $id: "semio:framework:process:image-detach",
  title: "Disk image detach port: the one place that detaches a disk image, the commands it runs, the protected images and the refusals.",
  definitions: {
    Protocol: {
      const: {
        version: 1,
        program: "/usr/bin/hdiutil",
        holderProgram: "/usr/sbin/lsof",
        listArguments: [
          "info",
          "-plist"
        ],
        politeArguments: [
          "detach",
          "<target>"
        ],
        forceArguments: [
          "detach",
          "-force",
          "<target>"
        ],
        holderArguments: [
          "-F",
          "pc",
          "+f",
          "--",
          "<mount>"
        ],
        wholeDevicePattern: "^(/dev/disk[0-9]+)(s[0-9]+)*$",
        commandMilliseconds: 120000,
        busyPattern: "[Rr]esource busy",
        busyAttempts: 5,
        busyPauseMilliseconds: 2000,
        forces: [
          "never",
          "unheld",
          "always"
        ],
        mountProgram: "/sbin/mount",
        unmountProgram: "/usr/sbin/diskutil",
        unmountArguments: [
          "unmount",
          "<target>"
        ],
        forceUnmountArguments: [
          "unmount",
          "force",
          "<target>"
        ],
        mountTablePattern: "^(\\S+) on (.+) \\(([^)]*)\\)$"
      }
    },
    Protected: {
      const: [
        {
          id: "cas-volume",
          owner: "cas-volume",
          parent: [
            ".cache",
            "semio"
          ],
          images: [
            "cas.sparsebundle",
            "cas.dmg",
            "cas.migrating.sparsebundle"
          ],
          mounts: [
            "cas",
            "cas.next"
          ],
          modules: [
            "🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🟦️.ts",
            "🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🗜️compact/🟦️.ts"
          ]
        }
      ]
    },
    Refusals: {
      const: {
        "protected-image": {
          en: "The disk image <image> belongs to a protected volume; only its own module may detach it.",
          de: "Das Abbild <image> gehoert zu einem geschuetzten Volume; nur sein eigenes Modul darf es aushaengen."
        },
        "protected-mount": {
          en: "The mount <mount> belongs to a protected volume; only its own module may detach it.",
          de: "Der Einhaengepunkt <mount> gehoert zu einem geschuetzten Volume; nur sein eigenes Modul darf es aushaengen."
        },
        "no-target": {
          en: "Neither a mount point nor a device was named for <image>.",
          de: "Fuer <image> wurde weder ein Einhaengepunkt noch ein Geraet genannt."
        },
        "not-a-mount": {
          en: "<mount> is not an absolute mount point.",
          de: "<mount> ist kein absoluter Einhaengepunkt."
        },
        "not-a-device": {
          en: "<device> is not a disk device.",
          de: "<device> ist kein Plattengeraet."
        },
        "outside-root": {
          en: "The mount <mount> lies outside <root>.",
          de: "Der Einhaengepunkt <mount> liegt ausserhalb von <root>."
        },
        unlisted: {
          en: "The image listing no longer shows <mount> or <device>; nothing was detached.",
          de: "Die Abbildliste zeigt <mount> oder <device> nicht mehr; nichts wurde ausgehaengt."
        },
        "other-image": {
          en: "<mount> is now backed by another image than <image>; nothing was detached.",
          de: "<mount> gehoert jetzt zu einem anderen Abbild als <image>; nichts wurde ausgehaengt."
        },
        "device-reused": {
          en: "The device number <device> now belongs to another image than <image>; nothing was detached.",
          de: "Die Geraetenummer <device> gehoert jetzt zu einem anderen Abbild als <image>; nichts wurde ausgehaengt."
        },
        "device-not-own": {
          en: "A device number is accepted only for an image the caller attached itself just now; use the mount point of <image>.",
          de: "Eine Geraetenummer gilt nur fuer ein Abbild, das der Aufrufer soeben selbst eingehaengt hat; den Einhaengepunkt von <image> verwenden."
        },
        "listing-failed": {
          en: "The image listing could not be read; nothing was detached.",
          de: "Die Abbildliste war nicht lesbar; nichts wurde ausgehaengt."
        },
        busy: {
          en: "The image <image> is in use and was not forced.",
          de: "Das Abbild <image> ist in Benutzung und wurde nicht erzwungen."
        },
        holders: {
          en: "A process still holds files on <image>; it was not forced.",
          de: "Ein Prozess haelt noch Dateien auf <image>; es wurde nicht erzwungen."
        },
        "holders-unknown": {
          en: "The holders of <image> could not be read; it was not forced.",
          de: "Die Halter von <image> waren nicht lesbar; es wurde nicht erzwungen."
        },
        failed: {
          en: "Detaching <image> failed.",
          de: "Das Aushaengen von <image> ist fehlgeschlagen."
        },
        cancelled: {
          en: "The detach of <image> was cancelled.",
          de: "Das Aushaengen von <image> wurde abgebrochen."
        }
      }
    },
    Texts: {
      const: {
        detaching: {
          en: "Detaching <image> at <target>.",
          de: "Haenge <image> bei <target> aus."
        },
        forcing: {
          en: "Forcing the detach of <image> at <target>.",
          de: "Erzwinge das Aushaengen von <image> bei <target>."
        }
      }
    },
    Law: {
      const: {
        description: "No source file outside the port may detach, eject or unmount a disk image or volume itself: a file that names a disk image tool and spells an argument list that starts with detach, eject or unmount (or the schema keys that hold such lists) is a caller; it goes through the port. A test file counts only when a process start call carries the detach, eject or unmount word itself; a file that lists the arguments of a faked tool is not a caller.",
        tools: "hdiutil|diskutil|disk-image-utility|nativeImageHdiutilProgram|nativeImageProgramV1",
        calls: [
          "\\[\\s*[\"'`](detach|eject|unmount|unmountDisk)[\"'`]",
          "\\b(detach|forceDetach|unmount|forceUnmount)(Arguments|Program)\\b"
        ],
        extensions: [
          "ts",
          "tsx",
          "mjs",
          "js",
          "rs",
          "py",
          "sh"
        ],
        excluded: [
          "💿️image-detach/",
          "🎫️tickets/",
          "node_modules/",
          ".cache/",
          "🗑️generated/",
          "/target/",
          "/🛡️detach/🟨️.mjs"
        ],
        shellCalls: "\\b(hdiutil|diskutil)\\s+(detach|eject|unmount)\\b",
        testPath: "/🧪️tests/",
        testCalls: "(spawnSync|execFileSync|execFile|execSync|Bun\\.spawn|Command::new|subprocess\\.(run|call)|captureOwnedCommandV1)\\([^;]{0,240}?[\"'`](detach|eject|unmount)[\"'`]",
        standaloneCopies: [
          "🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛡️detach/🟨️.mjs",
          "🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🛡️detach/🟨️.mjs"
        ],
        standaloneBuild: "🔨️modules/🏃️process/💿️image-detach/🟨️.mjs"
      }
    }
  }
};

/* 🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts */
var protocol = __️_default.definitions.Protocol.const;
var guarded = __️_default.definitions.Protected.const;
var refusals = __️_default.definitions.Refusals.const;
var texts = __️_default.definitions.Texts.const;
var fill = (template, values) => template.replace(/<([A-Za-z]+)>/gu, (whole, name) => values[name] ?? whole);
var wholeDevice = new RegExp(protocol.wholeDevicePattern, "u");
var IMAGE_DETACH_PROTOCOL_V1 = Object.freeze({ protocol, protected: guarded, refusals, texts });
var issued = new WeakSet;
function issueProtectedImageOwnerV1(id) {
  if (!guarded.some((row) => row.owner === id))
    throw new Error("Unknown protected image owner " + id);
  const owner = Object.freeze({ id });
  issued.add(owner);
  return owner;
}
var protectedBy = (path, kind, real) => {
  for (const candidate of new Set([path, real(path)])) {
    const parts = candidate.split("/").filter(Boolean), name = parts.pop() ?? "";
    const hit = guarded.find((row) => row[kind].includes(name) && row.parent.every((part, index) => parts[parts.length - row.parent.length + index] === part));
    if (hit !== undefined)
      return hit;
  }
  return;
};
var isProtectedDiskImageV1 = (path, real = realPathV1) => protectedBy(path, "images", real) !== undefined || protectedBy(path, "mounts", real) !== undefined;
function planImageDetachV1(rows, request, owner, real = (path) => path) {
  const refuse = (reason) => ({ action: "refuse", reason });
  const denied = (path, kind) => {
    const hit = protectedBy(path, kind, real);
    return hit !== undefined && hit.owner !== owner;
  };
  const image = real(request.image);
  if (denied(request.image, "images"))
    return refuse("protected-image");
  if (request.mount === undefined && request.device === undefined)
    return refuse("no-target");
  let byMount, byDevice, whole = "";
  if (request.mount !== undefined) {
    if (!request.mount.startsWith("/") || request.mount.startsWith("/dev/"))
      return refuse("not-a-mount");
    const at = real(request.mount);
    if (request.root !== undefined && !at.startsWith(real(request.root).replace(/\/+$/u, "") + "/"))
      return refuse("outside-root");
    if (denied(at, "mounts"))
      return refuse("protected-mount");
    byMount = rows.filter((row) => row.mounts.some((mount) => real(mount) === at));
    if (byMount.length === 0)
      return refuse("unlisted");
  }
  if (request.device !== undefined) {
    const match = wholeDevice.exec(request.device);
    if (match === null)
      return refuse("not-a-device");
    whole = match[1];
    if (request.mount === undefined && request.deviceAttachedByCaller !== true)
      return refuse("device-not-own");
    byDevice = rows.filter((row) => row.devices.includes(whole));
    if (byDevice.length === 0)
      return refuse("unlisted");
  }
  const listed = [...byMount ?? byDevice ?? []];
  if (listed.some((row) => denied(row.image, "images")))
    return refuse("protected-image");
  if (byMount !== undefined && byDevice !== undefined && (byMount.some((row) => !byDevice.includes(row)) || byDevice.some((row) => !byMount.includes(row))))
    return refuse("device-reused");
  if (listed.some((row) => real(row.image) !== image))
    return refuse(byMount === undefined ? "device-reused" : "other-image");
  return { action: "detach", target: request.mount ?? whole, mounts: Object.freeze(listed.flatMap((row) => [...row.mounts])) };
}
var decode = (text) => text.replace(/&(lt|gt|amp|quot|apos);/gu, (_, name) => ({ lt: "<", gt: ">", amp: "&", quot: '"', apos: "'" })[name]);
function parseDiskImagePlistV1(text) {
  const tokens = [...text.replace(/<\?[\s\S]*?\?>|<!DOCTYPE[^>]*>|<!--[\s\S]*?-->/gu, "").matchAll(/<(\/?)([A-Za-z]+)[^>]*?(\/?)>|([^<]+)/gu)].map((row) => row[2] !== undefined ? { name: row[2], close: row[1] === "/", empty: row[3] === "/" } : { text: decode(row[4]) });
  let at = 0;
  const value = () => {
    while (tokens[at] !== undefined && "text" in tokens[at])
      at++;
    const open = tokens[at++];
    if (open === undefined || !("name" in open) || open.close)
      throw new Error("Property list value expected");
    const { name } = open;
    if (name === "true" || name === "false") {
      if (!open.empty)
        at++;
      return name === "true";
    }
    if (name === "dict" || name === "array") {
      const dict = {}, list = [];
      if (!open.empty)
        for (;; ) {
          const next = tokens[at];
          if (next === undefined)
            throw new Error("Property list closes too early");
          if ("text" in next) {
            at++;
            continue;
          }
          if (next.close) {
            at++;
            break;
          }
          if (name === "array") {
            list.push(value());
            continue;
          }
          if (next.name !== "key")
            throw new Error("Property list key expected");
          at++;
          const key = tokens[at] !== undefined && "text" in tokens[at] ? tokens[at++].text : "";
          at++;
          dict[key] = value();
        }
      return name === "dict" ? dict : list;
    }
    let body = "";
    if (!open.empty) {
      if (tokens[at] !== undefined && "text" in tokens[at])
        body = tokens[at++].text;
      at++;
    }
    return name === "integer" || name === "real" ? Number(body) : body;
  };
  for (;; ) {
    const first = tokens[at];
    if (first !== undefined && "text" in first)
      at++;
    else
      break;
  }
  const open = tokens[at];
  if (open !== undefined && "name" in open && open.name === "plist") {
    at++;
    const result = value();
    return result;
  }
  return value();
}
var wholeDiskOfV1 = (device) => wholeDevice.exec(device)?.[1] ?? device;
function diskImageRowsOfOutputV1(text, real = realPathV1) {
  try {
    return diskImageRowsOfInfoV1(parseDiskImagePlistV1(text), real);
  } catch {
    return;
  }
}
function diskImageRowsOfInfoV1(document, real = realPathV1) {
  const images = document?.images;
  if (!Array.isArray(images))
    return [];
  return images.flatMap((row) => {
    const path = row["image-path"];
    if (typeof path !== "string" || path === "")
      return [];
    const entities = Array.isArray(row["system-entities"]) ? row["system-entities"] : [];
    const devices = [...new Set(entities.flatMap((entity) => typeof entity["dev-entry"] === "string" ? [wholeDiskOfV1(entity["dev-entry"])] : []))];
    const mounts = entities.flatMap((entity) => typeof entity["mount-point"] === "string" ? [entity["mount-point"]] : []);
    return [Object.freeze({ image: real(path), devices: Object.freeze(devices), mounts: Object.freeze(mounts) })];
  });
}
function realPathV1(path) {
  try {
    return realpathSync(path);
  } catch {
    return resolve(path);
  }
}
var systemImageRunV1 = (program, args) => {
  const ran = spawnSync(program, [...args], { encoding: "utf8", timeout: protocol.commandMilliseconds, maxBuffer: 1 << 26 });
  return { status: ran.status, stdout: ran.stdout ?? "", message: (ran.error?.message ?? ran.stderr ?? "").trim() };
};
var systemImageRunAsyncV1 = (program, args) => new Promise((done) => {
  execFile(program, [...args], { encoding: "utf8", timeout: protocol.commandMilliseconds, maxBuffer: 1 << 26 }, (error, stdout, stderr) => done({ status: error === null ? 0 : typeof error.code === "number" ? error.code : null, stdout: String(stdout ?? ""), message: (error === null ? String(stderr ?? "") : error.message).trim() }));
});
function imageRunOfThrowingV1(run) {
  return async (program, args) => {
    try {
      const out = await run(program, args);
      return { status: 0, stdout: typeof out === "string" ? out : String(out?.stdout ?? "") };
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      return { status: Number(/exited with status (\d+)/u.exec(message)?.[1] ?? 1), message };
    }
  };
}
var fillArguments = (template, values) => template.map((part) => fill(part, values));
var holderCount = (ran) => ran.status === 1 ? 0 : ran.status === 0 ? new Set((ran.stdout ?? "").split(`
`).filter((line) => /^p[0-9]+$/u.test(line))).size : -1;
function* detachSteps(request, real) {
  const owner = request.owner !== undefined && issued.has(request.owner) ? request.owner.id : undefined, force = request.force ?? "never";
  const verdictOf = function* () {
    const rows = yield { op: "list" };
    return rows === undefined ? { action: "refuse", reason: "listing-failed" } : planImageDetachV1(rows, request, owner, real);
  };
  const say = (key, target) => request.say?.(["en", "de"].map((language) => fill(texts[key][language], { image: request.image, target })).join(" / "));
  let verdict = yield* verdictOf();
  if (verdict.action === "refuse")
    return { detached: false, forced: false, reason: verdict.reason };
  let failure = {};
  if (force !== "direct") {
    say("detaching", verdict.target);
    const polite = yield { op: "run", program: protocol.program, args: fillArguments(protocol.politeArguments, { target: verdict.target }) };
    if (polite.status === 0)
      return { detached: true, forced: false };
    failure = { status: polite.status, message: polite.message };
    if (force === "never")
      return { detached: false, forced: false, reason: "busy", ...failure };
    if (force === "unheld") {
      const holders = yield { op: "holders", mounts: verdict.mounts };
      if (holders !== 0)
        return { detached: false, forced: false, reason: holders < 0 ? "holders-unknown" : "holders", ...failure };
    }
    verdict = yield* verdictOf();
    if (verdict.action === "refuse")
      return { detached: false, forced: false, reason: verdict.reason, ...failure };
  }
  say("forcing", verdict.target);
  const ran = yield { op: "run", program: protocol.program, args: fillArguments(protocol.forceArguments, { target: verdict.target }) };
  return ran.status === 0 ? { detached: true, forced: true } : { detached: false, forced: true, reason: "failed", status: ran.status, message: ran.message };
}
var holdersOf = (mounts, one) => mounts.reduce((sum, mount) => {
  const count = holderCount(one(mount));
  return sum < 0 || count < 0 ? -1 : sum + count;
}, 0);
function parseMountTableV1(text, real = (path) => path) {
  const pattern = new RegExp(protocol.mountTablePattern, "u");
  return text.split(`
`).flatMap((line) => {
    const match = pattern.exec(line);
    return match === null ? [] : [Object.freeze({ device: match[1], mount: real(match[2]) })];
  });
}
function planVolumeUnmountV1(table, request, owner, real = (path) => path) {
  const refuse = (reason) => ({ action: "refuse", reason });
  if (!request.mount.startsWith("/") || request.mount.startsWith("/dev/"))
    return refuse("not-a-mount");
  const at = real(request.mount), hit = protectedBy(at, "mounts", real);
  if (request.root !== undefined && !at.startsWith(real(request.root).replace(/\/+$/u, "") + "/"))
    return refuse("outside-root");
  if (hit !== undefined && hit.owner !== owner)
    return refuse("protected-mount");
  const rows = table.filter((row) => real(row.mount) === at);
  if (rows.length === 0)
    return refuse("unlisted");
  if (request.device !== undefined && rows.some((row) => row.device !== request.device))
    return refuse("device-reused");
  return { action: "unmount", target: request.byDevice === true && request.device !== undefined ? request.device.replace(/^\/dev\//u, "") : request.mount };
}
function* unmountSteps(request, real) {
  const owner = request.owner !== undefined && issued.has(request.owner) ? request.owner.id : undefined;
  const verdictOf = function* () {
    const table = yield { op: "table" };
    return table === undefined ? { action: "refuse", reason: "listing-failed" } : planVolumeUnmountV1(table, request, owner, real);
  };
  let verdict = yield* verdictOf();
  if (verdict.action === "refuse")
    return { detached: false, forced: false, reason: verdict.reason };
  let failure = {};
  if (request.direct !== true) {
    const polite = yield { op: "run", program: protocol.unmountProgram, args: fillArguments(protocol.unmountArguments, { target: verdict.target }) };
    if (polite.status === 0)
      return { detached: true, forced: false };
    failure = { status: polite.status, message: polite.message };
    if (request.force !== true)
      return { detached: false, forced: false, reason: "busy", ...failure };
    verdict = yield* verdictOf();
    if (verdict.action === "refuse")
      return { detached: false, forced: false, reason: verdict.reason, ...failure };
  }
  const ran = yield { op: "run", program: protocol.unmountProgram, args: fillArguments(protocol.forceUnmountArguments, { target: verdict.target }) };
  return ran.status === 0 ? { detached: true, forced: true } : { detached: false, forced: true, reason: "failed", status: ran.status, message: ran.message };
}
function unmountVolumeV1(request, ports = { run: systemImageRunV1 }, real = realPathV1) {
  const steps = unmountSteps(request, real);
  let answer;
  for (;; ) {
    const next = steps.next(answer);
    if (next.done)
      return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "table") {
      const ran = ports.run(protocol.mountProgram, []);
      answer = ran.status === 0 ? parseMountTableV1(ran.stdout ?? "", real) : undefined;
    } else
      answer = ports.run(step.program, step.args);
  }
}
async function unmountVolumeAsyncV1(request, ports = { run: systemImageRunAsyncV1 }, real = realPathV1) {
  const steps = unmountSteps(request, real);
  let answer;
  for (;; ) {
    const next = steps.next(answer);
    if (next.done)
      return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "table") {
      const ran = await ports.run(protocol.mountProgram, []);
      answer = ran.status === 0 ? parseMountTableV1(ran.stdout ?? "", real) : undefined;
    } else
      answer = await ports.run(step.program, step.args);
  }
}
function detachDiskImageV1(request, ports = { run: systemImageRunV1 }, real = realPathV1) {
  const steps = detachSteps(request, real);
  let answer;
  for (;; ) {
    const next = steps.next(answer);
    if (next.done)
      return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "list") {
      if (ports.list !== undefined)
        answer = ports.list();
      else {
        const ran = ports.run(protocol.program, protocol.listArguments);
        answer = ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
      }
    } else if (step.op === "run")
      answer = ports.run(step.program, step.args);
    else
      answer = holdersOf(step.mounts, (mount) => ports.run(protocol.holderProgram, fillArguments(protocol.holderArguments, { mount })));
  }
}
async function detachDiskImageAsyncV1(request, ports = { run: systemImageRunAsyncV1 }, real = realPathV1) {
  const steps = detachSteps(request, real);
  let answer;
  for (;; ) {
    const next = steps.next(answer);
    if (next.done)
      return next.value;
    request.check?.();
    const step = next.value;
    if (step.op === "list") {
      if (ports.list !== undefined)
        answer = await ports.list();
      else {
        const ran = await ports.run(protocol.program, protocol.listArguments);
        answer = ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
      }
    } else if (step.op === "run")
      answer = await ports.run(step.program, step.args);
    else {
      let sum = 0;
      for (const mount of step.mounts) {
        const count = holderCount(await ports.run(protocol.holderProgram, fillArguments(protocol.holderArguments, { mount })));
        sum = sum < 0 || count < 0 ? -1 : sum + count;
      }
      answer = sum;
    }
  }
}
function listDiskImagesV1(ports = { run: systemImageRunV1 }, real = realPathV1) {
  if (process.platform !== "darwin")
    return [];
  const ran = ports.run(protocol.program, protocol.listArguments);
  return ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
}
async function listDiskImagesAsyncV1(ports = { run: systemImageRunAsyncV1 }, real = realPathV1) {
  if (process.platform !== "darwin")
    return [];
  const ran = await ports.run(protocol.program, protocol.listArguments);
  return ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
}
function imageDetachRefusalTextV1(reason, values = {}) {
  return ["en", "de"].map((language) => fill(refusals[reason][language], values)).join(" / ");
}
function requireImageDetachedV1(result, request) {
  if (result.detached)
    return;
  const text = imageDetachRefusalTextV1(result.reason ?? "failed", { image: request.image, mount: request.mount, device: request.device, root: request.root });
  throw new Error(result.status !== undefined && result.message ? result.message : text);
}
async function guardedImageDetachArgumentsV1(request, ports) {
  const rows = await listDiskImagesAsyncV1(ports), full = { image: request.image, device: request.device, deviceAttachedByCaller: true };
  const verdict = rows === undefined ? { action: "refuse", reason: "listing-failed" } : planImageDetachV1(rows, full, undefined, realPathV1);
  if (verdict.action !== "detach")
    throw new Error(imageDetachRefusalTextV1(verdict.reason, { image: request.image, device: request.device }));
  return fillArguments(request.force === true ? protocol.forceArguments : protocol.politeArguments, { target: verdict.target });
}
var isBusyDetachFailureV1 = (text) => new RegExp(protocol.busyPattern, "u").test(text);
async function detachUnmountedDiskImageAsyncV1(request, ports, real = realPathV1) {
  const refused = (reason) => ({ detached: false, forced: false, reason });
  if (isProtectedDiskImageV1(request.image, real))
    return refused("protected-image");
  if (!/^\/dev\/disk[0-9]+$/u.test(request.device))
    return refused("not-a-device");
  const list = async () => {
    if (ports.list)
      return ports.list();
    const ran = await ports.run(protocol.program, protocol.listArguments);
    return ran.status === 0 ? diskImageRowsOfOutputV1(ran.stdout ?? "", real) : undefined;
  };
  const inspect = (rows) => {
    if (rows === undefined)
      return "listing-failed";
    const image = real(request.image), matches = rows.filter((row) => real(row.image) === image);
    if (matches.length !== 1)
      return "unlisted";
    const row = matches[0];
    if (isProtectedDiskImageV1(row.image, real))
      return "protected-image";
    if (row.mounts.length !== 0)
      return "busy";
    if (!row.devices.includes(request.device))
      return "unlisted";
    if (rows.some((other) => other !== row && other.devices.includes(request.device)))
      return "device-reused";
    return;
  };
  for (let pass = 0;pass < 2; pass++) {
    request.check?.();
    await request.verify();
    request.check?.();
    const reason = inspect(await list());
    if (reason !== undefined)
      return refused(reason);
  }
  request.check?.();
  const result = await ports.run(protocol.program, fillArguments(protocol.politeArguments, { target: request.device }));
  return result.status === 0 ? { detached: true, forced: false } : { detached: false, forced: false, reason: "failed", status: result.status, message: result.message };
}
export {
  IMAGE_DETACH_PROTOCOL_V1,
  detachDiskImageAsyncV1,
  detachDiskImageV1,
  detachUnmountedDiskImageAsyncV1,
  diskImageRowsOfInfoV1,
  diskImageRowsOfOutputV1,
  guardedImageDetachArgumentsV1,
  imageDetachRefusalTextV1,
  imageRunOfThrowingV1,
  isBusyDetachFailureV1,
  isProtectedDiskImageV1,
  issueProtectedImageOwnerV1,
  listDiskImagesAsyncV1,
  listDiskImagesV1,
  parseDiskImagePlistV1,
  parseMountTableV1,
  planImageDetachV1,
  planVolumeUnmountV1,
  realPathV1,
  requireImageDetachedV1,
  systemImageRunAsyncV1,
  systemImageRunV1,
  unmountVolumeAsyncV1,
  unmountVolumeV1,
  wholeDiskOfV1
};
