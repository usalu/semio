/** 📚️ Hands the files an import action asked for to the guest as natural source pages, one file after the other. */
import type { PluginWasmHandle } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import type { ActionDefinition, AppDefinition } from "@semio-tech/framework";
import type { ShellNoticeV1 } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { decodePackValue } from "@semio-tech/framework/packs";
import type { DocumentTransferDetailV1 } from "../../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

/** 📚️ What an import action declares about the file it takes; declaring it is the capability for the paged route. */
export type NaturalFileActionV1 = Readonly<{ accept: readonly string[]; mediaType: string; maximumBytes: number }>;

/** 📚️ Reads an action's file declaration from its argument defaults `fileAccept`, `fileMediaType` and `fileMaximumBytes`. */
export function naturalFileActionV1(app: AppDefinition, actionId: string): NaturalFileActionV1 | null {
  const verbs: readonly Readonly<{ id: string; args?: ActionDefinition["args"] }>[] = [...(app.actions ?? []), ...app.windowKinds.flatMap((kind) => kind.actions ?? []), ...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])];
  const defaults = new Map((verbs.find((candidate) => candidate.id === actionId)?.args ?? []).map((argument) => [argument.id, argument.default]));
  const accept = defaults.get("fileAccept");
  const mediaType = defaults.get("fileMediaType");
  const maximumBytes = defaults.get("fileMaximumBytes");
  if (typeof accept !== "string" || typeof mediaType !== "string" || typeof maximumBytes !== "number" || maximumBytes < 1) return null;
  const extensions = accept.split(",").map((entry) => entry.trim().toLowerCase()).filter((entry) => /^\.[a-z0-9]+$/u.test(entry));
  return extensions.length === 0 ? null : { accept: extensions, mediaType, maximumBytes };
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

/** 🧯️ The guest's words behind a failed file: the notice on its refusal, or what a refused actor action carried. */
function refusalTold(error: unknown): NaturalFileToldV1 | null {
  const carried = error instanceof Error ? /^action-guest-refused: ([a-z][a-z0-9_.-]*): (.*)$/su.exec(error.message) : null;
  return carried ? { code: carried[1]!, message: carried[2]! } : naturalFileToldV1((error as { fault?: unknown } | null)?.fault);
}

/** 🚨️ Which notice a failed file gets. */
function failureNotice(error: unknown): NaturalFileActionNoticeV1 {
  const message = error instanceof Error ? error.message : "";
  if (message === "action-read-only") return "import-read-only";
  return INTERRUPTED.test(message) ? "import-interrupted" : "action-file-failed";
}

export async function sendNaturalFilesToActionV1({ spec, actionId, args, instanceId, send, files, track, notify, word, show, current }: Readonly<{
  spec: NaturalFileActionV1;
  actionId: string;
  args: Uint8Array;
  instanceId: number;
  send: NonNullable<PluginWasmHandle["sendNaturalSourceAction"]>;
  files: readonly (Pick<File, "name" | "size" | "slice">)[];
  track: (name: string) => NaturalFileActionTaskV1;
  notify: (notice: NaturalFileActionNoticeV1, name: string, options?: DocumentTransferDetailV1) => void;
  word: (told: NaturalFileToldV1) => ShellNoticeV1;
  show: (words: ShellNoticeV1) => void;
  current: () => boolean;
}>): Promise<void> {
  for (const file of files) {
    if (!current()) return;
    const extension = /\.[^.]*$/u.exec(file.name)?.[0].toLowerCase() ?? "";
    if (file.size < 1 || file.size > spec.maximumBytes || !spec.accept.includes(extension)) {
      if (file.size > spec.maximumBytes) notify("import-size-limit", file.name, { maximumBytes: spec.maximumBytes });
      else notify("action-file-failed", file.name);
      continue;
    }
    const task = track(file.name);
    try {
      await send(instanceId, { formatKind: actionId, extension, mediaType: spec.mediaType, binary: true }, { id: actionId, args }, file, {
        signal: task.signal,
        progress: task.progress,
        notice: (packed) => {
          const told = naturalFileToldV1(packed);
          if (told) show(word(told));
        },
      });
    } catch (error) {
      if (!task.signal.aborted) console.warn(`[os-shell] ${actionId} could not take ${file.name}`, error);
      if (task.signal.aborted) notify("import-cancelled", file.name);
      else {
        const told = refusalTold(error);
        notify(failureNotice(error), file.name, told ? { detail: word(told).text } : undefined);
      }
      if (task.signal.aborted) return;
    } finally {
      task.finish();
    }
  }
}
