import { NaturalSourceErrorV1 } from "../../../../🔌️PluginRuntime/📚️natural-source/🟦️.ts";
import { createHostedNaturalSourceSenderV1 } from "../../../../🔌️PluginRuntime/📚️natural-source/🌐️hosted/🟦️.ts";
import { yieldPluginUiContinuation } from "../../../../🔌️PluginRuntime/⏩️continuation-yield/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../../🛫️spawned-session/🟦️.ts";
/** 📚️ Hands the files an import action asked for to the guest as natural source pages, one file after the other. */
import { SemioFaultError } from "@semio-tech/framework";
import { TYPED_OPERATION_UNDECODABLE_FAULT } from "../../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import type { PluginWasmHandle } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import type { ActionDefinition, AppDefinition } from "@semio-tech/framework";
import type { ShellNoticeV1 } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { decodePackValue, encodePackValue } from "@semio-tech/framework/packs";
import type { DocumentTransferDetailV1 } from "../../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

/** 📚️ What an import action declares about the file it takes; declaring it is the capability for the paged route. */
/** 🧺️ With `maximumCount` one operation takes several files: `maximumBytes` then bounds their total. */
export type NaturalFileActionV1 = Readonly<{ accept: readonly string[]; mediaType: string; maximumBytes: number; maximumCount?: number; named?: true }>;
/** 🧾️ One file of a several-file operation, in the order its bytes follow each other. */
export type NaturalFileEntryV1 = Readonly<{ name: string; mediaType: string; byteLength: number }>;

const EXTENSIONS: ReadonlyMap<string, readonly string[]> = new Map([
  ["image/png", [".png"]],
  ["image/jpeg", [".jpg", ".jpeg"]],
  ["image/gif", [".gif"]],
  ["image/webp", [".webp"]],
  ["image/bmp", [".bmp"]],
  ["image/tiff", [".tiff", ".tif"]],
  ["image/svg+xml", [".svg"]],
  ["application/pdf", [".pdf"]],
  ["application/json", [".json"]],
  ["model/obj", [".obj"]],
  ["model/stl", [".stl"]],
]);

/** 🗂️ Keeps requested picker types that the action can take, or shows its declared extensions. */
export function naturalFilePickerAcceptV1(spec: NaturalFileActionV1, requested: string): string {
  const supports = (mediaType: string) => EXTENSIONS.get(mediaType)?.some(extension => spec.accept.includes(extension));
  const compatible = new Set(requested.split(",").map(entry => entry.trim().toLowerCase()).flatMap(entry => {
    if (entry.startsWith(".")) return spec.accept.includes(entry) ? [entry] : [];
    if (!entry.endsWith("/*")) return supports(entry) ? [entry] : [];
    const prefix = entry.slice(0, -1);
    return [...EXTENSIONS].flatMap(([mediaType, extensions]) => {
      if (!mediaType.startsWith(prefix)) return [];
      const declared = extensions.filter(extension => spec.accept.includes(extension));
      return declared.length ? [mediaType, ...declared] : [];
    });
  }));
  const mediaType = spec.mediaType.toLowerCase();
  const extensions = EXTENSIONS.get(mediaType);
  if (mediaType.startsWith("model/") && extensions?.every(extension => compatible.has(extension))) compatible.add(mediaType);
  return compatible.size > 0 ? [...compatible].join(",") : spec.accept.join(",");
}

function declaredVerbs(app: AppDefinition): readonly Readonly<{ id: string; label?: ActionDefinition["label"]; args?: ActionDefinition["args"] }>[] {
  return [...(app.actions ?? []), ...app.windowKinds.flatMap((kind) => kind.actions ?? []), ...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])];
}

/** 🔎️ The first verb of `app` whose file declaration accepts `fileName`'s extension, for a file no editor opens. */
export function naturalFileEntryV1(app: AppDefinition, fileName: string): Readonly<{ id: string; label?: ActionDefinition["label"] }> | null {
  const extension = /\.[^.]*$/u.exec(fileName)?.[0].toLowerCase() ?? "";
  return declaredVerbs(app).find((verb) => naturalFileActionV1(app, verb.id)?.accept.includes(extension)) ?? null;
}

/** 📚️ Reads an action's file declaration from its argument defaults `fileAccept`, `fileMediaType`, `fileMaximumBytes` and `fileMaximumCount`; an action that declares `fileName` is told each file's name and the shell's language. */
export function naturalFileActionV1(app: AppDefinition, actionId: string): NaturalFileActionV1 | null {
  const defaults = new Map((declaredVerbs(app).find((candidate) => candidate.id === actionId)?.args ?? []).map((argument) => [argument.id, argument.default]));
  const accept = defaults.get("fileAccept");
  const mediaType = defaults.get("fileMediaType");
  const maximumBytes = defaults.get("fileMaximumBytes");
  if (typeof accept !== "string" || typeof mediaType !== "string" || typeof maximumBytes !== "number" || maximumBytes < 1) return null;
  const extensions = accept.split(",").map((entry) => entry.trim().toLowerCase()).filter((entry) => /^\.[a-z0-9]+$/u.test(entry));
  const maximumCount = defaults.get("fileMaximumCount");
  return extensions.length === 0 ? null : { accept: extensions, mediaType, maximumBytes, ...(typeof maximumCount === "number" && maximumCount > 1 ? { maximumCount } : {}), ...(defaults.has("fileName") ? { named: true as const } : {}) };
}

export type NaturalFileActionTaskV1 = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void; finish: () => void }>;
export type NaturalFileActionNoticeV1 = "import-size-limit" | "import-cancelled" | "import-read-only" | "import-interrupted" | "action-file-failed";

const INTERRUPTED = /action-owner-mismatch|action-state-unconfirmed|action-child-unavailable|mailbox closed|completion unconfirmed|owner-retired|stale-owner/u;

/** 📢️ What the guest said about a file: the fault a shell notice table words. */
export type NaturalFileToldV1 = Readonly<{ code: string; severity?: "info" | "warning" | "error"; message?: string; params?: Readonly<Record<string, string>> }>;

/** 📦️ Reads the packed notice of a receipt; anything else says nothing. */
export function naturalFileToldV1(packed: unknown): NaturalFileToldV1 | null {
  if (!(packed instanceof Uint8Array)) return null;
  try {
    const told = decodePackValue(packed) as Partial<NaturalFileToldV1> | null;
    return typeof told?.code === "string" ? (told as NaturalFileToldV1) : null;
  } catch {
    return null;
  }
}

/** 🧯️ The guest's words behind a failed file: its typed fault, the notice on its refusal, or what a refused actor action carried. */
export function naturalFileRefusalV1(error: unknown): NaturalFileToldV1 | null {
  if (error instanceof SemioFaultError) {
    const { code, severity, message, params } = error.fault;
    return code === TYPED_OPERATION_UNDECODABLE_FAULT ? null : { code, severity: severity === "fatal" ? "error" : severity, message, ...(params === undefined ? {} : { params }) };
  }
  const carried = error instanceof Error ? /^action-guest-refused: ([a-z][a-z0-9_.-]*): (.*)$/su.exec(error.message) : null;
  return carried ? { code: carried[1]!, message: carried[2]! } : naturalFileToldV1((error as { fault?: unknown } | null)?.fault);
}

/** 🚨️ Which notice a failed file gets. */
function failureNotice(error: unknown): NaturalFileActionNoticeV1 {
  const message = error instanceof Error ? error.message : "";
  if (message === "action-read-only") return "import-read-only";
  return INTERRUPTED.test(message) ? "import-interrupted" : "action-file-failed";
}

/** 📚️ Sends the files one after the other, or all as one operation when the action declares `maximumCount`: their bytes joined,
 * listed by `batchArgs`. A file the declaration refuses is left out and named. */
export async function sendNaturalFilesToActionV1({ spec, actionId, args, namedArgs, batchArgs, instanceId, send, files, track, notify, word, show, current }: Readonly<{
  spec: NaturalFileActionV1;
  actionId: string;
  args: Uint8Array;
  namedArgs?: (name: string) => Uint8Array;
  batchArgs?: (files: readonly NaturalFileEntryV1[]) => Uint8Array;
  instanceId: number;
  send: NonNullable<PluginWasmHandle["sendNaturalSourceAction"]>;
  files: readonly (Pick<File, "name" | "size" | "slice"> & Partial<Pick<File, "type">>)[];
  track: (name: string) => NaturalFileActionTaskV1;
  notify: (notice: NaturalFileActionNoticeV1, name: string, options?: DocumentTransferDetailV1) => void;
  word: (told: NaturalFileToldV1) => ShellNoticeV1;
  show: (words: ShellNoticeV1) => void;
  current: () => boolean;
}>): Promise<void> {
  const batch = spec.maximumCount !== undefined && batchArgs !== undefined;
  const admitted: { file: Blob | (typeof files)[number]; name: string; extension: string; size: number; mediaType: string }[] = [];
  let total = 0;
  for (const file of files) {
    if (!current()) return;
    const named = /\.[^.]*$/u.exec(file.name)?.[0].toLowerCase() ?? "";
    const mediaType = (file.type ?? "").split(";", 1)[0]!.trim().toLowerCase();
    const extension = spec.accept.includes(named) ? named : EXTENSIONS.get(mediaType)?.find((entry) => spec.accept.includes(entry));
    const tooLarge = (batch ? total + file.size : file.size) > spec.maximumBytes;
    if (file.size < 1 || tooLarge || extension === undefined || (batch && admitted.length >= spec.maximumCount!)) {
      if (tooLarge) notify("import-size-limit", file.name, { maximumBytes: spec.maximumBytes });
      else notify("action-file-failed", file.name);
      continue;
    }
    total += file.size;
    admitted.push({ file, name: file.name, extension, size: file.size, mediaType: file.type ?? "" });
  }
  const operations = !batch ? admitted.map((entry) => ({ ...entry, args: spec.named && namedArgs !== undefined ? namedArgs(entry.name) : args })) : admitted.length === 0 ? [] : [{
    file: new Blob(admitted.map((entry) => entry.file as Blob)),
    name: admitted.map((entry) => entry.name).join(", "),
    extension: admitted[0]!.extension,
    args: batchArgs(admitted.map((entry) => ({ name: entry.name, mediaType: entry.mediaType, byteLength: entry.size }))),
  }];
  for (const { file, name, extension, args: operationArgs } of operations) {
    if (!current()) return;
    const task = track(name);
    try {
      await send(instanceId, { formatKind: actionId, extension, mediaType: spec.mediaType, binary: true }, { id: actionId, args: operationArgs }, file, {
        signal: task.signal,
        progress: task.progress,
        notice: (packed) => {
          if (!current()) return;
          const told = naturalFileToldV1(packed);
          if (told) show(word(told));
        },
      });
    } catch (error) {
      if (!current()) return;
      if (error instanceof NaturalSourceErrorV1 && (error.reason === "unconfirmed-retirement" || error.reason === "unconfirmed-publication")) {
        notify("import-interrupted", name);
        return;
      }
      if (!task.signal.aborted) console.warn(`[os-shell] ${actionId} could not take ${name}`, error);
      if (task.signal.aborted) notify("import-cancelled", name);
      else {
        const told = naturalFileRefusalV1(error);
        notify(failureNotice(error), name, told ? { detail: word(told).text } : undefined);
      }
    } finally {
      task.finish();
    }
    if (task.signal.aborted) return;
  }
}

/** 📥️ Sends one selected file to its exact declared action under the invoking effect's ownership. */
export async function invokeNaturalFileActionV1({ core, effectOwner, app, file, actionId, args, task }: Readonly<{
  core: ShellCoreAfterSpawnedSession;
  effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
  app: AppDefinition;
  file: File;
  actionId: string;
  args: Readonly<Record<string, unknown>>;
  task: Pick<NaturalFileActionTaskV1, "signal" | "progress">;
}>): Promise<void> {
  const { session } = effectOwner;
  if (session.app.id !== app.id) throw new Error("action-owner-mismatch");
  const spec = naturalFileActionV1(app, actionId);
  const extension = /\.[^.]*$/u.exec(file.name)?.[0].toLowerCase() ?? "";
  if (spec === null || !spec.accept.includes(extension) || file.size < 1 || file.size > spec.maximumBytes) throw new Error("action-file-declaration-refused");
  const actor = effectOwner.browserActor === undefined ? null : core.directBrowserActorForSession(session);
  const local = actor === null && effectOwner.browserActor === undefined ? core.loadedPlugins.find((entry) => entry.handle.pluginId === session.pluginId)?.handle : undefined;
  const current = () => core.isCurrentEffectOwner(effectOwner) && (actor === null
    ? effectOwner.browserActor === undefined && local === effectOwner.plugin
    : effectOwner.browserActor?.current() === true);
  const checkOwner = () => {
    if (!current()) throw new Error("action-owner-mismatch");
  };
  const check = () => {
    task.signal.throwIfAborted();
    checkOwner();
  };
  check();
  const hosted = actor === null ? undefined : effectOwner.browserActor?.crossNaturalSource;
  const send = actor === null ? local?.sendNaturalSourceAction : hosted && createHostedNaturalSourceSenderV1({
    cross: hosted, publish: (result) => { checkOwner(); return core.publishBrowserActorResult(actor, result, effectOwner); }, yieldTurn: yieldPluginUiContinuation, now: () => performance.now(),
  });
  if (send === undefined || (local !== undefined && local.commitHold === undefined)) throw new Error("action-child-unavailable");
  const release = local === undefined ? undefined : await local.commitHold!(session.instanceId, false);
  try {
    check();
    await send(session.instanceId, { formatKind: actionId, extension, mediaType: spec.mediaType, binary: true }, { id: actionId, args: encodePackValue(args) }, file, { signal: task.signal, progress: task.progress });
    if (local !== undefined) for (const entry of core.openDocumentSessionsRef.current.values()) {
      if (entry.plugin === local && entry.session.instanceId === session.instanceId) await entry.persistence.published();
    }
  } finally {
    release?.();
  }
}
