/** 🗂️ The per-anchor panel tab selection, stable while nothing it shows changes. */
import { useCallback, useRef } from "../../../⚛️react-port/🟦️.ts";
import type { Anchor, PanelTabNode, PanelTabSelectionOptions } from "@semio-tech/ui-react";

/** 👁️ What the panel tab bars show; a new builder is handed out only when one of these changes. */
export type PanelSelectionShownV1 = Readonly<{
  anchors: Readonly<Record<Anchor, readonly PanelTabNode[]>>;
  panels: Readonly<Record<Anchor, { readonly visible: boolean }>>;
  activePaths: Readonly<Record<Anchor, readonly string[]>>;
  pathMemory: Readonly<Record<string, string>>;
}>;

/** 🖱️ What a press does; read at the moment of the press, so it may close over anything. */
export type PanelSelectionActionsV1 = Readonly<{
  onVisibleChange: (anchor: Anchor, visible: boolean) => void;
  onActiveTabPathChange: (anchor: Anchor, path: readonly string[]) => void;
  onPathMemoryChange: (memory: Readonly<Record<string, string>>) => void;
  drillOnOpen: NonNullable<PanelTabSelectionOptions["drillOnOpen"]>;
}>;

/** 🗂️ Builds each anchor's {@link PanelTabSelectionOptions}. The builder's identity follows {@link PanelSelectionShownV1}
 * alone, so chrome memoized on it (the footer) does not render again for a change it does not show, such as a tool key. */
export function usePanelSelectionPropsV1({ anchors, panels, activePaths, pathMemory }: PanelSelectionShownV1, actions: PanelSelectionActionsV1): (anchor: Anchor) => PanelTabSelectionOptions {
  const latest = useRef(actions);
  latest.current = actions;
  return useCallback(
    (anchor: Anchor): PanelTabSelectionOptions => ({
      tabs: anchors[anchor],
      visible: panels[anchor].visible,
      onVisibleChange: (visible) => latest.current.onVisibleChange(anchor, visible),
      activeTabPath: activePaths[anchor],
      onActiveTabPathChange: (path) => latest.current.onActiveTabPathChange(anchor, path),
      pathMemory,
      onPathMemoryChange: (memory) => latest.current.onPathMemoryChange(memory),
      drillOnOpen: anchor === "bottom-middle" ? (path, memory) => latest.current.drillOnOpen(path, memory) : undefined,
    }),
    [anchors, panels, activePaths, pathMemory],
  );
}
