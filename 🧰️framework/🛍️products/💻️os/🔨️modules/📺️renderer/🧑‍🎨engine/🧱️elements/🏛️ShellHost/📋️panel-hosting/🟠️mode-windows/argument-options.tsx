/** 🗂️ Binds the argument pick lists of one window to the way its document is reached: the mounted plugin instance, or the verified actor of a server-hosted document. */
import { type ReactNode, useContext } from "../../../⚛️react-port/🟦️.ts";
import type { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import type { RetainedBrowserActorUiV1 } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import { type ArgumentOptionsSource, ArgumentOptionsContext, argumentOptionsSource } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts";

export function mountedArgumentOptions(plugin: PluginWasmHandle | undefined, instanceId: number, language: string): ArgumentOptionsSource {
  return argumentOptionsSource(async (capability, payload, signal) => plugin?.queryInstance?.(instanceId, capability, payload, signal), language);
}

export function actorArgumentOptions(actor: RetainedBrowserActorUiV1, surfaceKey: string, store: UiDocumentStore, language: string): ArgumentOptionsSource {
  return argumentOptionsSource(async (capability, payload, signal) => {
    if (actor.identity === null) return undefined;
    const result = await actor.queries.query({ spaceId: actor.scope.spaceId, documentId: actor.scope.documentId, clientInstanceId: actor.clientInstanceId, verifiedSurfaceId: actor.verifiedSurfaceId, activationGeneration: actor.activationGeneration, surfaceKey, surfaceRevision: store.getRevisionSnapshot() }, capability, new TextDecoder("utf-8", { fatal: true }).decode(payload), signal);
    return result?.outcome === "answered" && result.answer !== undefined ? new TextEncoder().encode(result.answer) : undefined;
  }, language);
}

/** 🪟️ Replaces the list source of the shell for one window and keeps the shell's live selection. */
function ArgumentOptionsWindow({ options, children }: { readonly options: ArgumentOptionsSource; readonly children: ReactNode }) {
  const shell = useContext(ArgumentOptionsContext);
  return <ArgumentOptionsContext.Provider value={{ options, selection: shell?.selection ?? (() => []) }}>{children}</ArgumentOptionsContext.Provider>;
}

export function argumentOptionsScope(options: ArgumentOptionsSource, node: ReactNode): ReactNode {
  return node === undefined ? undefined : <ArgumentOptionsWindow options={options}>{node}</ArgumentOptionsWindow>;
}
