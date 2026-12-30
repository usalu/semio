import { createHash } from "node:crypto";

const shellStore = `/** 🕹️ Owns the reducer's current state for synchronous readers and React subscribers. */
export function createShellStoreV1(initial: ShellState) {
  let state = initial;
  const listeners = new Set<() => void>();
  const getSnapshot = () => state;
  const subscribe = (listener: () => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; };
  const dispatch = (action: ShellAction) => {
    const next = shellReducer(state, action);
    if (next === state) return;
    state = next;
    for (const listener of [...listeners]) listener();
  };
  return { getSnapshot, subscribe, dispatch, ref: { get current() { return state; } } };
}

`;

const entries = [
  ["/🐚️Shell/🕹️shell-store/🟦️.ts", "d6e74c50f6586577ebb095603ef8115ec3d56b70646b187ff475c96b863a1890", [
    ['export function shellReducer(state: ShellState, action: ShellAction): ShellState {', shellStore + 'export function shellReducer(state: ShellState, action: ShellAction): ShellState {'],
  ]],
  ["/🏛️ShellHost/🧩️shell-core-state/🟦️.ts", "790f359589aab7c9ba5f6ee59d59560cc35ade1c5af15949cffca75e2161c366", [
    ['  useReducer,\n', '  useSyncExternalStore,\n'],
    ['createLocalInteractionStoreV1, initialShellState, shellReducer', 'createLocalInteractionStoreV1, createShellStoreV1, initialShellState, shellReducer'],
    ['  const [shellState, rawDispatch] = useReducer(shellReducer, undefined, () => initialShellState({ pluginFilter, plugins, locks, defaults, storage: scope.storage, locale: scope.i18n.language as UiLocale }));', '  const [shellStore] = useState(() => createShellStoreV1(initialShellState({ pluginFilter, plugins, locks, defaults, storage: scope.storage, locale: scope.i18n.language as UiLocale })));\n  const shellState = useSyncExternalStore(shellStore.subscribe, shellStore.getSnapshot, shellStore.getSnapshot);\n  core.shellStateRef = shellStore.ref;\n  const rawDispatch = shellStore.dispatch;'],
    ['() => Object.values(localInteraction.get().selection).some((entry) => entry.ids.length > 0));', '() => Object.values(localInteraction.get().selection).some((entry) => entry.ids.length > 0), () => shellStore.getSnapshot().layout.panels);'],
  ]],
  ["/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx", "451f81455f83722786da73563d0e2d83fb745b04b1b55853bbea768f26f8ad75", [
    ['tutorialPlaying, tutorialRecording, shellState, core, overlayDialog', 'tutorialPlaying, tutorialRecording, core, overlayDialog'],
    ['"tutorialPlaying" | "tutorialRecording" | "shellState" | "overlayDialog"', '"tutorialPlaying" | "tutorialRecording" | "overlayDialog"'],
    ['  const shellStateRef = useRef(shellState);\n  core.shellStateRef = shellStateRef;\n  shellStateRef.current = shellState;', '  const shellStateRef = core.shellStateRef;'],
  ]],
  ["/🏛️ShellHost/🎮️focus-and-input/🟦️.tsx", "c1d7d30bc02032ef3d8c0c59642a65bbdeaaf32ead3a7c37cf51d93b822483ce", [
    ['tutorialPlaying, tutorialRecording, shellState, overlayDialog', 'tutorialPlaying, tutorialRecording, overlayDialog'],
    ['tutorialPlaying, tutorialRecording, shellState, core, overlayDialog', 'tutorialPlaying, tutorialRecording, core, overlayDialog'],
  ]],
  ["/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx", "cc3ec515b9afed5fd371932b74639baf8d33c0257b01b849024f28ee7b257e99", [
    ['export function useCanvas({ hostMode,', 'export function useCanvas({ shellState, hostMode,'],
    ['localCatalog, shellStateRef, currentDocumentRuntimeKey', 'localCatalog, currentDocumentRuntimeKey'],
    [' | "localCatalog" | "shellStateRef" | "currentDocumentRuntimeKey"', ' | "localCatalog" | "currentDocumentRuntimeKey"'],
    ['Pick<ShellCoreAfterPanelHosting, "spawnedWorkspacesRef">', 'Pick<ShellCoreAfterPanelHosting, "spawnedWorkspacesRef" | "shellState">'],
    ['  const statuses = shellStateRef.current.sync.syncStatusByDocumentId;', '  const statuses = shellState.sync.syncStatusByDocumentId;'],
  ]],
  ["/🏛️ShellHost/🖼️canvas-footer/🟦️.tsx", "f33336a002d989e97385ff76646f9146b47c18e6a3727b56ea069b310ca8850d", [
    ['localCatalog, shellStateRef, currentDocumentRuntimeKey', 'localCatalog, currentDocumentRuntimeKey', 2],
    ['useCanvas({ spawnedWorkspacesRef: core.spawnedWorkspacesRef,', 'useCanvas({ shellState: core.shellState, spawnedWorkspacesRef: core.spawnedWorkspacesRef,'],
  ]],
  ["/🏛️ShellHost/🪟️panel-exclusivity/🟦️.ts", "386d1bac05357946c7e7b01131187ec04b81c7406d4fe210f622bc5ba142cdc3", [
    ['selectionPending: () => boolean = () => false): Dispatch<ShellAction>', 'selectionPending: () => boolean = () => false, readPanels?: () => PanelsState): Dispatch<ShellAction>'],
    ['  const panelsRef = useRef(panels);', '  const panelsSourceRef = useRef(readPanels);\n  panelsSourceRef.current = readPanels;\n  const panelsRef = useRef(panels);'],
    ['    const current = panelsRef.current;', '    const current = panelsSourceRef.current?.() ?? panelsRef.current;'],
    ['(anchor) => panelsRef.current[anchor].visible', '(anchor) => (panelsSourceRef.current?.() ?? panelsRef.current)[anchor].visible'],
  ]],
];

export const shellSyncInputsV1 = entries.map(([path, sha256]) => ({ path, sha256 }));

/** 🧪 Applies the exact proposed edits in memory to their pinned live preimages. */
export function transformShellSyncV1(code, id, instrument = false) {
  if (!id.includes("/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/")) return undefined;
  const entry = entries.find(([suffix]) => id.endsWith(suffix));
  if (!entry) return undefined;
  if (createHash("sha256").update(code).digest("hex") !== entry[1]) throw Error("Shell integration preimage changed: " + id);
  for (const [before, after, count = 1] of entry[2]) {
    if (code.split(before).length - 1 !== count) throw Error("Shell integration anchor differs: " + id + " " + before);
    code = code.replaceAll(before, after);
  }
  if (instrument && id.endsWith("/🏛️ShellHost/🧩️shell-core-state/🟦️.ts")) code = code.replace("  core.shellStateRef = shellStore.ref;", "  core.shellStateRef = shellStore.ref;\n  (globalThis as any).__bimTestShellStore = shellStore;");
  if (instrument && id.endsWith("/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx")) code = code.replace("  const statuses = shellState.sync.syncStatusByDocumentId;", "  const statuses = shellState.sync.syncStatusByDocumentId;\n  (globalThis as any).__bimTestRenderState = shellState;");
  return code;
}
