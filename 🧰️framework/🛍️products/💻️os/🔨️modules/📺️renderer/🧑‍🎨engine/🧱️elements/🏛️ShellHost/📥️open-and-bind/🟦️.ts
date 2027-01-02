import { artifactRefUri, parseDialectCoordinate, parseSurfaceAppId, type ArtifactDialect } from "@semio-tech/framework";
import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { PickedFileFlowPortV1, PickedFileTaskV1 } from "../📂️picked-file-opening/🟦️.ts";

/** 🪢️ Keeps a picked file for the requesting program and binds its address or captures its verified snapshot. */
export type NaturalBindV1 = Readonly<{ action: string; captureAction?: string; extensions: readonly string[] }>;

/** 🧾️ Reads the hidden `bindAction` and `extensions` arguments of the Open file verb; without both it is a plain open. */
export function naturalBindV1(args: unknown): NaturalBindV1 | null {
  const { bindAction, captureAction, extensions } = (typeof args === "object" && args !== null ? args : {}) as Readonly<{ bindAction?: unknown; captureAction?: unknown; extensions?: unknown }>;
  if (typeof bindAction !== "string" || bindAction === "" || typeof extensions !== "string") return null;
  const offered = extensions.split(",").map((extension) => extension.trim().toLowerCase()).filter((extension) => extension.length > 1 && extension.startsWith("."));
  if (offered.length === 0) return null;
  const bind = { action: bindAction, extensions: offered };
  return typeof captureAction === "string" && captureAction !== "" ? { ...bind, captureAction } : bind;
}

type NaturalBindSnapshotV1 = Readonly<{ hash: string; size: number }>;

/** 🪝️ What binding needs from the shell beside the Open file flow. */
export type NaturalBindPortV1<TOwner, TPicked> = Readonly<{
  invokingAlive: () => boolean;
  keep: (owner: TOwner, instanceId: number, task: PickedFileTaskV1) => Promise<Readonly<{ artifactId: string; snapshot?: NaturalBindSnapshotV1; retireImportedInstance?: boolean }> | null>;
  show: (owner: TOwner, instanceId: number, task: PickedFileTaskV1) => Promise<boolean>;
  returnToInvoker: () => void;
  dispatch: (action: string, args: Readonly<{ value: string }>) => unknown;
  capture: (action: string, file: TPicked, args: NaturalBindSnapshotV1 & Readonly<{ value: string }>, task: PickedFileTaskV1) => Promise<void>;
  tell: (text: string, kind: "warning" | "error") => void;
  report: (message: string, error: unknown) => void;
  locale: () => string;
}>;

const dialectOfV1 = (artifactRef: string): ArtifactDialect => (artifactRef.includes("#") ? parseSurfaceAppId(artifactRef).dialect : parseDialectCoordinate(artifactRef));

/** 📥️ Delivers the kept file to its requesting editor and presents it when the host retains the imported instance. */
export function boundPickedFileFlowV1<TOwner, TPicked extends Readonly<{ name: string }>>(flow: PickedFileFlowPortV1<TOwner, TPicked>, bind: NaturalBindV1, port: NaturalBindPortV1<TOwner, TPicked>): PickedFileFlowPortV1<TOwner, TPicked> {
  let routed = "";
  let name = "";
  let selected: TPicked | undefined;
  const tell = (key: keyof typeof vocabulary, kind: "warning" | "error"): void =>
    port.tell(localizedLabelTextV1(vocabulary[key], port.locale()).replaceAll("{file}", name).replaceAll("{extensions}", bind.extensions.join(", ")), kind);
  return {
    ...flow,
    select: async () => {
      const picked = await flow.select();
      if (picked === undefined) return undefined;
      name = picked.name;
      if (bind.extensions.some((extension) => name.toLowerCase().endsWith(extension))) return picked;
      tell("wrongExtension", "warning");
      return undefined;
    },
    resolveOwner: (route, picked, task) => {
      selected = picked;
      routed = route.artifactRef;
      return flow.resolveOwner(route, picked, task);
    },
    commit: async (owner, instanceId, task, adopt) => {
      const kept = await port.keep(owner, instanceId, task);
      if (kept === null) return false;
      task.signal.throwIfAborted();
      if (!port.invokingAlive()) tell("sessionGone", "warning");
      else {
        try {
          const value = artifactRefUri({ artifactId: kept.artifactId, dialect: dialectOfV1(routed) });
          if (bind.captureAction === undefined) await port.dispatch(bind.action, { value });
          else {
            if (selected === undefined || kept.snapshot === undefined) throw new Error("natural-file.capture-source-unavailable");
            await port.capture(bind.captureAction, selected, { value, ...kept.snapshot }, task);
          }
        } catch (error) {
          task.signal.throwIfAborted();
          port.report("kept file could not be bound", error);
          tell("bindFailed", "error");
        }
      }
      task.signal.throwIfAborted();
      if (kept.retireImportedInstance) {
        adopt();
        await flow.destroy(owner, instanceId);
        return true;
      }
      try {
        if ((await port.show(owner, instanceId, task)) && port.invokingAlive()) port.returnToInvoker();
      } catch (error) {
        port.report("kept file could not be shown", error);
      }
      return true;
    },
    notify: (outcome) => {
      if (outcome.kind !== "opened") flow.notify(outcome);
    },
  };
}

/** 📂️ A program's request to open an artifact it links, come back and then run `thenAction`. */
export type LinkedOpenV1 = Readonly<{ documentId: string; thenAction: string }>;

/** 🧾️ Reads `documentId` and `thenAction` of an `os.open-artifact` replay; without both it is an ordinary opening. */
export function linkedOpenV1(args: unknown): LinkedOpenV1 | null {
  const { documentId, thenAction } = (typeof args === "object" && args !== null ? args : {}) as Readonly<{ documentId?: unknown; thenAction?: unknown }>;
  return typeof documentId === "string" && documentId !== "" && typeof thenAction === "string" && thenAction !== "" ? { documentId, thenAction } : null;
}

/** 🪝️ What opening a linked artifact needs from the shell; `openKept` shows the document only when `show` is set. */
export type LinkedOpenPortV1 = Readonly<{
  hasTabs: boolean;
  invokingAlive: () => boolean;
  isKept: (documentId: string) => boolean;
  openKept: (documentId: string, show: boolean) => Promise<boolean>;
  openOther: () => Promise<void>;
  returnToInvoker: () => void;
  dispatch: (action: string) => unknown;
}>;

/** 📂️ Opens the linked artifact (a document kept on this device from its archive, any other one as usual), goes back and runs
 * the asking program's follow-up. */
export async function openLinkedArtifactV1(request: LinkedOpenV1, port: LinkedOpenPortV1): Promise<void> {
  if (!port.invokingAlive()) return;
  if (port.isKept(request.documentId)) {
    if (!await port.openKept(request.documentId, port.hasTabs)) return;
  } else await port.openOther();
  if (!port.invokingAlive()) return;
  if (port.hasTabs) port.returnToInvoker();
  if (port.invokingAlive()) await port.dispatch(request.thenAction);
}
