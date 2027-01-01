/** 🗺️ The element-host registry: the one contract the generic React renderer reads to find the concrete element hosts it mounts.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}. The Interpreter knows only this contract; the composition root (`🪢️ElementHosts`) registers the concrete scene hosts, the extension hosts and the document-selection port, so no host is imported by the Interpreter.
 */

import type { ComponentKind, ComponentSceneHostProps } from "@semio-tech/framework";
import { createContext, useCallback, useContext, useSyncExternalStore, type ComponentType } from "../../⚛️react-port/🟦️.ts";
import type { ComponentSceneHostResolverV1, ExtensionHostPropsV1, ExtensionHostResolverV1 } from "../🧩️host-contract/🟦️.ts";

//#region ComponentSceneHostRegistry
const componentSceneHosts = new Map<ComponentKind, ComponentSceneHostResolverV1>();

/** 🧭️ Registers the host that renders one `ComponentKind`; the returned function retires exactly this registration. */
export function registerComponentSceneHostV1(kind: ComponentKind, resolve: ComponentSceneHostResolverV1): () => void {
  componentSceneHosts.set(kind, resolve);
  return () => {
    if (componentSceneHosts.get(kind) === resolve) componentSceneHosts.delete(kind);
  };
}

/** 🧭️ The scene host registered for `kind` as the component this lane mounts, or `undefined` when the composition root supplied none; the one place a registered host becomes a React component. */
export function resolveComponentSceneHost(kind: ComponentKind): ComponentType<ComponentSceneHostProps> | undefined {
  return componentSceneHosts.get(kind)?.() as ComponentType<ComponentSceneHostProps> | undefined;
}
//#endregion ComponentSceneHostRegistry

//#region ExtensionHostRegistry
const extensionHostResolvers = new Set<ExtensionHostResolverV1>();

/** 🧩️ Registers a resolver of extension hosts; the returned function retires exactly this registration. */
export function registerExtensionHostV1(resolve: ExtensionHostResolverV1): () => void {
  extensionHostResolvers.add(resolve);
  return () => {
    extensionHostResolvers.delete(resolve);
  };
}

/** 🧩️ The extension host the first registered resolver owns for `extensionId` as the component this lane mounts, or `undefined` when none does; the one place a registered host becomes a React component. */
export function resolveExtensionHost(extensionId: string): ComponentType<ExtensionHostPropsV1> | undefined {
  for (const resolve of extensionHostResolvers) {
    const host = resolve(extensionId);
    if (host !== undefined) return host as ComponentType<ExtensionHostPropsV1>;
  }
  return undefined;
}
//#endregion ExtensionHostRegistry

//#region LeftoverSelectionPort
/** 🌲️ The document-scoped selection a guest's leftover publication leaves behind, as far as a retained tree reads it. */
export type LeftoverSelectionOverlayV1 = { readonly ids: readonly string[] };

/** 🌲️ The document selection a tree row reads: its subscription, its current overlay and its row predicate. */
export type LeftoverSelectionPortV1 = {
  readonly subscribe: (listener: () => void, root?: object, program?: string | null) => () => void;
  readonly overlay: (root?: object, program?: string | null) => LeftoverSelectionOverlayV1 | null;
  readonly itemSelected: (itemId: string, leftoverIds: readonly string[] | undefined) => boolean;
};

const NO_LEFTOVER_SELECTION: LeftoverSelectionPortV1 = { subscribe: () => () => {}, overlay: () => null, itemSelected: () => false };

let leftoverSelectionPort: LeftoverSelectionPortV1 = NO_LEFTOVER_SELECTION;

/** 🌲️ Supplies the document selection every retained tree reads; the returned function retires exactly this port. */
export function registerLeftoverSelectionPortV1(port: LeftoverSelectionPortV1): () => void {
  leftoverSelectionPort = port;
  return () => {
    if (leftoverSelectionPort === port) leftoverSelectionPort = NO_LEFTOVER_SELECTION;
  };
}

/** 🧭️ Observe one registered selection without importing the concrete scene host. */
export function subscribeLeftoverSelectionV1(listener: () => void, root?: object, program?: string | null): () => void {
  return leftoverSelectionPort.subscribe(listener, root, program);
}

/** 🌳️ Read the current program's selection through its registered port. */
export function leftoverSelectionOverlayV1(root?: object, program?: string | null): LeftoverSelectionOverlayV1 | null {
  return leftoverSelectionPort.overlay(root, program);
}

/** 🌲️ Subscribe each retained tree to its own shell and program. */
export function useLeftoverSelectionV1(): LeftoverSelectionOverlayV1 | null {
  const { root, program } = useContext(InteractionSelectionContextV1);
  const subscribe = useCallback((listener: () => void) => subscribeLeftoverSelectionV1(listener, root, program), [root, program]);
  const read = () => leftoverSelectionOverlayV1(root, program);
  return useSyncExternalStore(subscribe, read, read);
}

/** 🌲️ Whether the registered document selection marks the tree row `itemId` selected. */
export function leftoverItemSelectedV1(itemId: string, leftoverIds: readonly string[] | undefined): boolean {
  return leftoverSelectionPort.itemSelected(itemId, leftoverIds);
}
//#endregion LeftoverSelectionPort

//#region InteractionSelectionPort
/** 🕹️ The shell's own per domain interaction selection, as far as a retained pick tree reads it: its subscription and the ids one domain holds, `null` while nothing has been observed yet. */
export type InteractionSelectionPortV1 = {
  readonly root?: object;
  readonly program?: string | null;
  readonly subscribe: (listener: () => void) => () => void;
  readonly selection: (domainId: string) => readonly string[] | null;
};

/** 🧭️ Binds retained document controls to their app instance and its world overlay scope. */
export function interactionSelectionPortV1(
  store: { readonly subscribe: InteractionSelectionPortV1["subscribe"]; readonly get: () => { readonly selection: Readonly<Record<string, { readonly ids: readonly string[] }>> } },
  root: object,
  program: string | null,
): InteractionSelectionPortV1 {
  return { root, program, subscribe: store.subscribe, selection: (domain) => store.get().selection[domain]?.ids ?? null };
}

const NO_INTERACTION_SELECTION: InteractionSelectionPortV1 = { subscribe: () => () => {}, selection: () => null };
export const InteractionSelectionContextV1 = createContext<InteractionSelectionPortV1>(NO_INTERACTION_SELECTION);

const idle = () => () => {};
const absent = () => null;

/** 🕹️ Reads the nearest shell's selection without subscribing decorative tables and trees. */
export function useInteractionSelectionV1(domain: string | null | undefined): readonly string[] | null {
  const port = useContext(InteractionSelectionContextV1);
  return useSyncExternalStore(domain ? port.subscribe : idle, domain ? () => port.selection(domain) : absent, absent);
}
//#endregion InteractionSelectionPort
