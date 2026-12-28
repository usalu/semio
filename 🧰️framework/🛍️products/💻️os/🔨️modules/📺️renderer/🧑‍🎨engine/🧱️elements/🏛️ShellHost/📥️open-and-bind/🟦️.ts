import { artifactRefUri, parseDialectCoordinate, parseSurfaceAppId, type ArtifactDialect } from "@semio-tech/framework";
import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { PickedFileFlowPortV1, PickedFileTaskV1 } from "../📂️picked-file-opening/🟦️.ts";

/** 🪢️ What an Open file gesture does instead of showing the new document: keep it open beside the asking one and run `action` on the program that asked, with the address of the kept one. */
export type NaturalBindV1 = Readonly<{ action: string; extensions: readonly string[] }>;


/** 🧾️ Reads the hidden `bindAction` and `extensions` arguments of the Open file verb; without both it is a plain open. */
export function naturalBindV1(args: unknown): NaturalBindV1 | null {
  const { bindAction, extensions } = (typeof args === "object" && args !== null ? args : {}) as Readonly<{ bindAction?: unknown; extensions?: unknown }>;
  if (typeof bindAction !== "string" || bindAction === "" || typeof extensions !== "string") return null;
  const offered = extensions.split(",").map((extension) => extension.trim().toLowerCase()).filter((extension) => extension.length > 1 && extension.startsWith("."));
  return offered.length === 0 ? null : { action: bindAction, extensions: offered };
}

/** 🪝️ What binding needs from the shell beside the Open file flow. */
export type NaturalBindPortV1<TOwner> = Readonly<{
  invokingAlive: () => boolean;
  keep: (owner: TOwner, instanceId: number, task: PickedFileTaskV1) => Promise<string | null>;
  show: (owner: TOwner, instanceId: number, task: PickedFileTaskV1) => Promise<boolean>;
  returnToInvoker: () => void;
  dispatch: (action: string, args: Readonly<{ value: string }>) => unknown;
  tell: (text: string, kind: "warning" | "error") => void;
  report: (message: string, error: unknown) => void;
  locale: () => string;
}>;

const dialectOfV1 = (artifactRef: string): ArtifactDialect => (artifactRef.includes("#") ? parseSurfaceAppId(artifactRef).dialect : parseDialectCoordinate(artifactRef));

/** 📥️ The Open file flow of a binding gesture: the document is kept and stays open, the asking program gets its address, and
 * a host with tabs then shows it as one and goes back to the asking program. A host without tabs keeps it open unseen. */
export function boundPickedFileFlowV1<TOwner, TPicked extends Readonly<{ name: string }>>(flow: PickedFileFlowPortV1<TOwner, TPicked>, bind: NaturalBindV1, port: NaturalBindPortV1<TOwner>): PickedFileFlowPortV1<TOwner, TPicked> {
  let routed = "";
  let name = "";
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
      routed = route.artifactRef;
      return flow.resolveOwner(route, picked, task);
    },
    commit: async (owner, instanceId, task) => {
      const artifactId = await port.keep(owner, instanceId, task);
      if (artifactId === null) return false;
      task.signal.throwIfAborted();
      if (!port.invokingAlive()) tell("sessionGone", "warning");
      else {
        try {
          await port.dispatch(bind.action, { value: artifactRefUri({ artifactId, dialect: dialectOfV1(routed) }) });
        } catch (error) {
          port.report("kept file could not be bound", error);
          tell("bindFailed", "error");
        }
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
