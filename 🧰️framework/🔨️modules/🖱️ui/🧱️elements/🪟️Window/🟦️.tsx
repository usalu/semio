// #region 🧲️Header
// 💻️ framework/ui/elements/🪟️Window/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { revealScrollFocus, useScrollFocus, useOverflowTabStop } from "../📜️Scrollable/focus.ts";
import { childElementId } from "../🆔️ElementId/🟦️.tsx";
import { ActionGroup, ActionGroupItem } from "../⚡️ActionGroup/🟦️.tsx";
import { surfaceClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { loadingBorderStateClass, waitingBorderStateClass } from "../../🔨️modules/🌀️status-border-presentation/🟦️.ts";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { useShellScopeOptional, NULL_SHELL_ROOT_REF, useShellKeydown, shellOwnsInputV1 } from "../🐚️ShellScope/🟦️.tsx";
import { SurfaceScope, getLevelZClass, useSurface } from "../🌈️Surface/🟦️.tsx";
import { paneFrameSyncV1, windowPaneMutationRelevantV1 } from "./⏱️pane-sync/🟦️.ts";
import { measureWindowChromeScrollClearancePx, windowChromeScrollClearanceVar, windowContentDeadLineVar } from "../🚧️WindowContentDeadLine/🟦️.tsx";
import { interactiveActiveFillClass } from "../../🔨️modules/🖱️interaction-presentation/🟦️.ts";
import type { UiStatus } from "@semio-tech/ui-styling";
import { ExternalLinkIcon, Minimize2Icon, Maximize2Icon, CloseIcon } from "../🔣️Icons/🟦️.tsx";
import { PaneHost, Pane, PANE_DEFAULT_SIZE } from "../📌️WindowPane/🟦️.tsx";
import { type EngagementSpec, type EngagementOption, Engagement, compactControlName, compactControlText, isTextControlIcon } from "../🎮️Engagement/🟦️.tsx";
import { type SearchSpec, UI_WINDOW_SEARCH, routeWindowSearchEscape, isUiTypingTarget, routeWindowSearchKeydown, Search, focusActiveSearchInput, routeEngagementKey, routeEngagementContext, adoptSearchDraft, SEARCH_LINE_REVEAL_EVENT_V1 } from "../🔍️WindowSearch/🟦️.tsx";
import { useUiKeybindingsByControlId } from "../../🔨️modules/🕹️control-keybinding-context/🟦️.tsx";
import { windowMeasuresDefaultWidthPx, windowMeasuresMinWidthPx, windowMeasuresMaxWidthPx, windowEngagementMaxWidthPx, WINDOW_PANE_MEASURES_ICON, WINDOW_PANE_ACTIONS_ICON, WINDOW_PANE_SEARCH_ICON, WINDOW_PANE_UTILITIES_ICON, windowChromeClearedTopOffset } from "../../🔨️modules/📐️window-measures/🟦️.ts";
import { useChromePanelSafeArea, chromePanelSafeAreaStyle, useShellChromePanelBoxes } from "../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { windowMeasuresBodyClass, windowEngagementBodyClass, utilityBarBodyClass } from "../../🔨️modules/🎨️chrome-class-names/🟦️.ts";
import { useUiMobile } from "../../🔨️modules/📱️ui-mobile-context/🟦️.tsx";
import { type WindowPaneId, type WindowPaneOpen, resolveWindowPaneExpansion, windowPaneExclusiveMaxWidthPx, windowPanesExclusive, windowUtilityBarOpensAtStartV1, windowPanePriority, windowQuickActionsCovered, windowBottomDockReservePx, registerEscapeSurfaceV1, ESCAPE_RANK_PANE_V1 } from "../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import { GhostRegionShell } from "../👻️PanelGhost/🟦️.tsx";
import { SharedBorderPrompt, SharedBorderRow } from "../🪢️SharedBorderRow/🟦️.tsx";
import { WindowFrameHostContext } from "../🗂️WindowChrome/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🌊️Window

export interface WindowConfig {
  id: string;
  children: React.ReactNode;
  defaultSize?: number;
  onDoubleClick?: () => void;
  className?: string;
  status?: UiStatus;
  error?: Error | null;
  skeleton?: React.ReactNode;
  onOpenInNewWindow?: () => void;
  onMaximize?: () => void;
  onMinimize?: () => void;
  onClose?: () => void;
  controls?: React.ReactNode;
  measures?: React.ReactNode;
  utilityBar?: React.ReactNode;
  /** 🧰️ Names what the Utilities rail has to show (the armed utility with options); the rail unfolds each time it changes to a new name, and stays foldable. Ignored on mobile, where the rail would cover the surface. */
  revealUtilityBar?: string;
  /** 🎛️ Controlled fold state for the Window Options (measures) rail (default true); externally settable so the introduction walkthrough can force-unfold a step's measure target into view. */
  measuresFolded?: boolean;
  /** 📏️ Fires when the user or a redirect toggles the Window Options rail fold state. */
  onMeasuresFoldedChange?: (folded: boolean) => void;
  /** 🛠️ Controlled fold state for the Utilities rail (default true); externally settable so the introduction walkthrough can force-unfold a step's utility anchor into view. */
  utilityBarFolded?: boolean;
  /** 🔔️ Fires when the user or a redirect toggles the Utilities rail fold state. */
  onUtilityBarFoldedChange?: (folded: boolean) => void;
  /** 🌳️ Categorized ad-hoc actions tree, merged into the top-left Actions pane below the active {@link engagement} (when present); folds to a chip by default. */
  actionPane?: React.ReactNode;
  /** ⬅️ Controlled fold state for the merged top-left Actions pane (default true); externally settable so the palette/keybinding redirect can force-unfold. */
  actionsFolded?: boolean;
  /** 🎬️ Fires when the user or a redirect toggles the Actions pane fold state. */
  onActionsFoldedChange?: (folded: boolean) => void;
  /** 💬️ Active engagement content (options/status/control) rendered above {@link actionPane} inside the same top-left Actions pane. */
  engagement?: EngagementSpec;
  /** 🔎️ Top-middle floating search pane: typed action input with autocomplete possibles. */
  search?: SearchSpec;
  active?: boolean;
  onActivate?: () => void;
  /** 📐️ When true, the window body grows to fill its dock pane (canvas hosts). */
  fill?: boolean;
}

/**
 * 🪟️ WindowProps holds the data fields for a WindowProps record.
 **/
interface WindowProps extends WindowConfig {
  isVisible?: boolean;
}

/** 🚨️ A failed window keeps its localized message and technical detail in one scrollable frame. */
const DefaultErrorDisplay: React.FC<{ error: Error }> = ({ error }) => {
  const errorLabel = useLabel("ui.common.error");
  return (
    <div role="group" aria-label={errorLabel} tabIndex={0} className="flex h-full min-h-0 w-full min-w-0 items-start overflow-auto overscroll-contain focus-visible:outline-2 focus-visible:-outline-offset-2">
      <SharedBorderPrompt alert message={<span className="min-w-0"><strong className="block text-foreground">{errorLabel}</strong>{error.message}</span>} />
    </div>
  );
};

/** 📐️ Share each window column between upper panes, the tool prompt and Utilities. */
function observeWindowPanes(body: HTMLElement) {
  const owner = body.ownerDocument.defaultView ?? window;
  let utility: HTMLElement | null = null;
  let observed = new Set<Element>();
  const observer = new ResizeObserver(() => frames.schedule());
  const frames = paneFrameSyncV1(() => {
    const upper = Array.from(body.querySelectorAll<HTMLElement>(':scope > [data-anchor^="top-"]'));
    const utilityPane = body.querySelector<HTMLElement>(':scope > [data-slot="utility-bar-overlay"]');
    utility = utilityPane?.querySelector<HTMLElement>('[data-slot="utility-bar-body"]') ?? null;
    const line = body.querySelector<HTMLElement>(':scope > [data-slot="window-tool-band"] [data-slot="window-interaction-line"]');
    const interaction = line?.parentElement;
    const prompt = interaction?.querySelector('[data-slot="window-tool-prompt-scroll"]');
    const overlaps = (a: DOMRect | undefined, b: DOMRect | undefined) => !!a && !!b && a.left < b.right && a.right > b.left;
    const chips = upper.map(pane => pane.querySelector('[data-slot="window-pane-chrome-toggle"]'));
    const next = new Set<Element>([body, ...upper, ...chips, interaction, line, prompt, utilityPane, utility, ...Array.from(utility?.children ?? [])].filter((node): node is Element => !!node));
    for (const node of observed) if (!next.has(node)) observer.unobserve(node);
    for (const node of next) if (!observed.has(node)) observer.observe(node);
    observed = next;
    const clearance = measureWindowChromeScrollClearancePx(body);
    const frame = body.getBoundingClientRect();
    const rail = utility?.getBoundingClientRect();
    const band = interaction?.getBoundingClientRect();
    const baseline = interaction?.parentElement?.getBoundingClientRect().bottom ?? frame.bottom;
    const stacked = overlaps(band, rail);
    const upperBoxes = upper.map((pane, index) => {
      const area = pane.getBoundingClientRect();
      return { area, capBottom: chips[index]?.getBoundingClientRect().bottom ?? area.top };
    });
    const firstFree = (area: DOMRect | undefined) => Math.max(frame.top, ...upperBoxes.filter(box => overlaps(box.area, area)).map(box => box.capBottom));
    const bandTop = firstFree(band);
    const railFloor = utilityPane?.getBoundingClientRect().bottom ?? frame.bottom;
    const fieldHeight = line?.getBoundingClientRect().height ?? 0;
    const railTopLimit = Math.max(firstFree(rail), stacked ? bandTop + fieldHeight : frame.top);
    const railLimit = Math.max(0, Math.min(railFloor - railTopLimit, frame.height / 2));
    const railTop = railFloor - Math.min(utility?.scrollHeight ?? 0, railLimit);
    const bandBottom = stacked ? Math.min(baseline, railTop) : baseline;
    const bandLimit = Math.max(fieldHeight, Math.min(bandBottom - bandTop, frame.height / 2));
    const bandHeight = Math.min(bandLimit, fieldHeight + (prompt?.scrollHeight ?? 0));
    for (const key of [windowChromeScrollClearanceVar, windowContentDeadLineVar]) {
      if (clearance > 0) body.style.setProperty(key, `${clearance}px`);
      else body.style.removeProperty(key);
    }
    upper.forEach((pane, index) => {
      const area = upperBoxes[index]!.area;
      const toolReserve = overlaps(area, band) ? frame.bottom - bandBottom + bandHeight : 0;
      const utilityReserve = overlaps(area, rail) ? frame.bottom - railTop : 0;
      pane.style.setProperty("--window-utility-reserve", `${Math.max(toolReserve, utilityReserve)}px`);
    });
    if (interaction) {
      interaction.style.maxHeight = `${bandLimit}px`;
      interaction.style.bottom = `${baseline - bandBottom}px`;
    }
    if (utility) utility.style.maxHeight = `${railLimit}px`;
  }, owner.requestAnimationFrame.bind(owner), owner.cancelAnimationFrame.bind(owner));
  const mutations = new MutationObserver(records => {
    if (windowPaneMutationRelevantV1(body, utility, records)) frames.schedule();
  });
  mutations.observe(body, { childList: true, subtree: true });
  return () => {
    mutations.disconnect();
    observer.disconnect();
    frames.dispose();
  };
}

/** 🧱️ Block space the docked bottom chip row (the Utilities chip) owns: top-anchored panes stop above it, and above any shell dock over the window's bottom edge ({@link windowBottomDockReservePx}), so their last rows and footers (e.g. Execute/Reset) are never covered. */
const windowBottomChipReserve = "var(--chip-row-height)";

const windowQuickActionsWidthVar = "--window-quick-actions-width";

/** ✍️ An option that only writes a value of the running tool, like `Radius: 1.086 m`; an axis pair is a choice, not a value. */
export function isToolValueOption(option: { readonly icon: EngagementOption["icon"] }): boolean {
  return isTextControlIcon(option.icon) && !compactControlText(option.icon).name;
}

/** 🪜️ The running tool's next step, its values and its keys, whether or not a panel is open. The step is announced by the window's live region, so it is not read twice.
 * In a window wider than a phone it is one line: the step and the values keep their room, the key hints give theirs up first, and the whole text is the line's tooltip.
 * In a narrower one it is a box that wraps. {@link WindowToolBand} places it. */
export const WindowToolPrompt: React.FC<{ readonly engagement: EngagementSpec; readonly result?: React.ReactNode }> = ({ engagement, result }) => {
  const prompt = reactHostPort.useRef<HTMLDivElement>(null);
  const step = engagement.status?.find((row) => row.id === "engagement-step");
  const visible = Boolean(engagement.sessionActive && step);
  useScrollFocus(prompt, visible);
  useOverflowTabStop(prompt, "horizontal", undefined, visible);
  reactHostPort.useLayoutEffect(() => {
    const node = prompt.current;
    if (!node || !visible) return;
    const sync = () => node.style.setProperty("--window-tool-prompt-width", `${node.clientWidth}px`);
    sync();
    const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(sync);
    observer?.observe(node);
    return () => observer?.disconnect();
  }, [visible]);
  if (!engagement.sessionActive || !step) return null;
  const values = engagement.options?.filter(isToolValueOption) ?? [];
  const rows = engagement.status?.filter((row) => row.id !== "engagement-step" && row.id !== "engagement-progress" && row.id !== "engagement-result") ?? [];
  const whole = [result, step.content, ...values.map((option) => (option.icon as { readonly text: string }).text), ...rows.map((row) => row.content)].filter((part) => typeof part === "string").join(" · ");
  return (
    <div ref={prompt} data-slot="window-tool-step" title={whole} className="flex max-w-full flex-col items-center gap-half border border-active-base bg-background px-single py-half text-center text-xs text-foreground @lg:pointer-events-auto @lg:h-full @lg:w-full @lg:flex-row @lg:justify-center-safe @lg:gap-x-double @lg:overflow-x-auto @lg:overflow-y-hidden @lg:overscroll-x-contain @lg:[scrollbar-width:none] @lg:whitespace-nowrap @lg:border-0 @lg:py-0">
      {result ? (
        <span data-slot="window-tool-step-result" aria-hidden="true" className="max-w-full break-words @lg:min-w-0 @lg:truncate">
          {result}
        </span>
      ) : null}
      <span data-slot="window-tool-step-text" aria-hidden="true" className="font-medium break-words @lg:min-w-0 @lg:truncate">
        {step.content}
      </span>
      {values.length ? (
        <SharedBorderRow wrap framed={false} className="max-w-full justify-center @lg:h-full @lg:w-max @lg:max-w-none @lg:shrink-0">
          {values.map((option) => (
            <button
              key={option.id}
              data-shared-border-cell=""
              type="button"
              data-slot="window-tool-value"
              title={(option.icon as { readonly text: string }).text}
              style={{ maxWidth: "var(--window-tool-prompt-width, 100%)" }}
              aria-pressed={option.pressed}
              data-state={option.pressed === undefined ? undefined : option.pressed ? "on" : "off"}
              className={cn("pointer-events-auto max-w-full shrink-0 break-words px-single font-mono underline @lg:truncate", option.pressed && interactiveActiveFillClass)}
              disabled={option.disabled || !option.onPress}
              onClick={option.onPress}
            >
              {(option.icon as { readonly text: string }).text}
            </button>
          ))}
        </SharedBorderRow>
      ) : null}
      {rows.map((row) => (
        <span key={row.id} data-slot="window-tool-step-row" className="@lg:min-w-0 @lg:shrink-[1000] @lg:truncate">
          {row.content}
        </span>
      ))}
    </div>
  );
};

/** 🪚️ Where the tool prompt and the last result go. In a window wider than a phone a band one line high is kept under the drawing, between the corner chips; its height
 * never changes, so the view does not move when a tool starts or ends. In a narrower window they lie over the drawing and only their values take a tap. */
export const WindowToolBand: React.FC<{ readonly engagement?: EngagementSpec; readonly result?: React.ReactNode; readonly children?: React.ReactNode }> = ({ engagement, result, children }) => {
  const prompt = engagement?.sessionActive && engagement.status?.some((row) => row.id === "engagement-step") ? (
    <WindowToolPrompt engagement={engagement} result={result} />
  ) : result ? (
    <div data-slot="window-tool-result" aria-hidden="true" title={typeof result === "string" ? result : undefined} className="flex max-w-full items-center @lg:pointer-events-auto">
      <span className="max-w-full truncate bg-background px-single text-xs text-foreground">{result}</span>
    </div>
  ) : null;
  return (
    <div data-slot="window-tool-band" className="@container relative shrink-0" style={{ paddingBottom: "var(--window-frame-bottom-clearance, 0px)" }}>
      <div className={cn("pointer-events-none absolute inset-x-0 bottom-[calc(var(--window-frame-bottom-clearance,0px)+var(--chip-row-height))] flex justify-center px-single @lg:static @lg:h-6 @lg:px-[5.75rem]", children && "@lg:items-end", getLevelZClass("pane"))}>
        {children ? (
          <SharedBorderRow orientation="vertical" data-shared-border-state="active" className="pointer-events-auto w-full max-w-[22rem]">
            {children}
            {prompt ? <div data-slot="window-tool-prompt-scroll" data-shared-border-cell="" className="min-h-0 overflow-y-auto bg-background @lg:h-6 [&>[data-slot=window-tool-step]]:w-full [&>[data-slot=window-tool-step]]:border-0">{prompt}</div> : null}
          </SharedBorderRow>
        ) : prompt}
      </div>
    </div>
  );
};

const Window: React.FC<WindowProps> = ({
  id,
  children,
  onDoubleClick,
  className = "",
  isVisible = true,
  status = "idle",
  error = null,
  skeleton,
  onOpenInNewWindow,
  onMaximize,
  onMinimize,
  onClose,
  controls,
  measures,
  measuresFolded: measuresFoldedProp,
  onMeasuresFoldedChange,
  utilityBar,
  revealUtilityBar,
  utilityBarFolded: utilityBarFoldedProp,
  onUtilityBarFoldedChange,
  actionPane,
  actionsFolded: actionsFoldedProp,
  onActionsFoldedChange,
  engagement,
  search,
  active = false,
  onActivate,
  fill = false,
}) => {
  const loading = status === "loading";
  const waiting = status === "waiting";
  const newWindowLabel = useLabel("ui.common.newWindow");
  const closeLabel = useLabel("ui.common.close");
  const controlsFocusLabel = useLabel("ui.common.focus");
  const controlsUnfocusLabel = useLabel("ui.common.unfocus");
  const windowOptionsLabel = useLabel("ui.common.windowOptions");
  const actionLabel = useLabel("ui.common.actions");
  const searchLabel = useLabel(UI_WINDOW_SEARCH.title);
  const utilitiesLabel = useLabel("ui.common.utilities");
  const mobile = useUiMobile();
  const hostedByFrame = reactHostPort.useContext(WindowFrameHostContext);
  const parent = useSurface();
  const owner = hostedByFrame ? parent : null;
  const level = owner?.level ?? "window";
  const bgClass = owner ? "bg-transparent" : surfaceClass;
  const focusControl = !mobile && (onMaximize || onMinimize);
  const shellScope = useShellScopeOptional();
  const windowRef = reactHostPort.useRef<HTMLDivElement>(null);
  const windowBodyRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [controlsContentNode, setControlsContentNode] = reactHostPort.useState<HTMLDivElement | null>(null);
  const [controlsContentWidthPx, setControlsContentWidthPx] = reactHostPort.useState(0);
  reactHostPort.useLayoutEffect(() => {
    const row = controlsContentNode?.parentElement;
    const reveal = () => { if (row) revealScrollFocus(row); };
    const sync = () => {
      setControlsContentWidthPx(controlsContentNode?.getBoundingClientRect().width ?? 0);
      reveal();
    };
    sync();
    if (!controlsContentNode || !row) return;
    const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(sync);
    observer?.observe(controlsContentNode);
    observer?.observe(row);
    row.addEventListener("focusin", reveal);
    return () => {
      observer?.disconnect();
      row.removeEventListener("focusin", reveal);
    };
  }, [controlsContentNode]);
  const [measuresFoldedInternal, setMeasuresFoldedInternal] = reactHostPort.useState(true);
  const measuresFolded = measuresFoldedProp ?? measuresFoldedInternal;
  const setMeasuresFolded = (folded: boolean) => {
    onMeasuresFoldedChange?.(folded);
    if (measuresFoldedProp === undefined) setMeasuresFoldedInternal(folded);
  };
  const [bodyWidthPx, setBodyWidthPx] = reactHostPort.useState(0);
  const [utilityBarFoldedInternal, setUtilityBarFoldedInternal] = reactHostPort.useState<boolean | null>(null);
  const utilityBarFolded = utilityBarFoldedProp ?? utilityBarFoldedInternal ?? !windowUtilityBarOpensAtStartV1(bodyWidthPx, windowMeasuresDefaultWidthPx, mobile);
  const setUtilityBarFolded = (folded: boolean) => {
    onUtilityBarFoldedChange?.(folded);
    if (utilityBarFoldedProp === undefined) setUtilityBarFoldedInternal(folded);
  };
  const [actionsFoldedInternal, setActionsFoldedInternal] = reactHostPort.useState(true);
  const actionsFolded = actionsFoldedProp ?? actionsFoldedInternal;
  const setActionsFolded = (folded: boolean) => {
    onActionsFoldedChange?.(folded);
    if (actionsFoldedProp === undefined) setActionsFoldedInternal(folded);
  };
  const [searchFolded, setSearchFolded] = reactHostPort.useState(true);
  const [measuresWidthPx, setMeasuresWidthPx] = reactHostPort.useState(windowMeasuresDefaultWidthPx);
  const [measuresResizeLeftActive, setMeasuresResizeLeftActive] = reactHostPort.useState(false);
  const controlsOwnRow = controlsContentWidthPx > 0 && bodyWidthPx > 0 && bodyWidthPx < controlsContentWidthPx + windowMeasuresMinWidthPx;
  const controlsWidthPx = controlsOwnRow ? 0 : controlsContentWidthPx;
  const availableWidth = bodyWidthPx > 0 ? Math.max(1, bodyWidthPx - controlsWidthPx) : 0;
  const compactToggle = availableWidth > 0 && availableWidth < windowPaneExclusiveMaxWidthPx;
  const measuresMaxWidthPx = Math.min(windowMeasuresMaxWidthPx, availableWidth || windowMeasuresMaxWidthPx);
  const measuresSize = Math.min(measuresWidthPx, measuresMaxWidthPx);
  const quickActionsRef = reactHostPort.useRef<HTMLDivElement | null>(null);
  const quickActionsSafeArea = useChromePanelSafeArea({ hostRef: windowBodyRef, affordanceRef: quickActionsRef, anchor: "top-left", yieldAxis: "either", gapPx: 0, enabled: !mobile });
  const engagementVisible = !!(engagement || actionPane);
  const interactionInput = search?.surface === "interaction" ? search : undefined;
  const searchVisible = Boolean(search && !interactionInput);
  const rawOpen: WindowPaneOpen = { engagement: engagementVisible && !actionsFolded, search: searchVisible && !searchFolded, measures: !!measures && !measuresFolded, utility: !!utilityBar && !utilityBarFolded };
  const panesExclusive = (open: WindowPaneOpen) => mobile || windowPanesExclusive(availableWidth, open, { engagement: open.search ? PANE_DEFAULT_SIZE : windowEngagementMaxWidthPx, search: PANE_DEFAULT_SIZE, measures: measuresSize });
  const exclusive = panesExclusive(rawOpen);
  const lastOpenedRef = reactHostPort.useRef<{ last: WindowPaneId | null; seen: WindowPaneOpen }>({ last: null, seen: { engagement: false, search: false, measures: false, utility: false } });
  for (const pane of ["utility", "measures", "search", "engagement"] as const) if (rawOpen[pane] && !lastOpenedRef.current.seen[pane]) lastOpenedRef.current.last = pane;
  lastOpenedRef.current.seen = rawOpen;
  const expanded = resolveWindowPaneExpansion(rawOpen, lastOpenedRef.current.last, exclusive);
  const engagementExpanded = expanded.engagement;
  const searchExpanded = expanded.search;
  const measuresExpanded = expanded.measures;
  const utilityExpanded = expanded.utility;
  const quickActionsCovered = windowQuickActionsCovered(expanded, exclusive);
  const [bottomDockPx, setBottomDockPx] = reactHostPort.useState(0);
  const chromePanels = useShellChromePanelBoxes(shellScope?.rootRef.current ?? undefined);
  reactHostPort.useLayoutEffect(() => {
    const body = windowBodyRef.current;
    if (!body || typeof ResizeObserver === "undefined") return;
    const owner = body.ownerDocument.defaultView ?? window;
    const boxes = chromePanels.map((panel) => panel.box);
    const frames = paneFrameSyncV1(() => {
      setBottomDockPx(windowBottomDockReservePx(body.getBoundingClientRect(), boxes));
    }, owner.requestAnimationFrame.bind(owner), owner.cancelAnimationFrame.bind(owner));
    const ro = new ResizeObserver(frames.schedule);
    ro.observe(body);
    return () => {
      ro.disconnect();
      frames.dispose();
    };
  }, [isVisible, chromePanels, fill]);
  const paneBlockEndReserve = bottomDockPx > 0 ? `calc(${windowBottomChipReserve} + ${bottomDockPx}px)` : windowBottomChipReserve;
  const topPaneReserve = interactionInput || (utilityExpanded && bodyWidthPx > 0) ? `max(${paneBlockEndReserve}, var(--window-utility-reserve, 0px))` : paneBlockEndReserve;
  const togglePane = (pane: WindowPaneId, shown: boolean, setFolded: (folded: boolean) => void) => {
    if (shown) return setFolded(true);
    lastOpenedRef.current.last = pane;
    setFolded(false);
    if (!panesExclusive({ ...rawOpen, [pane]: true })) return;
    if (pane !== "engagement" && rawOpen.engagement) setActionsFolded(true);
    if (pane !== "search" && rawOpen.search) setSearchFolded(true);
    if (pane !== "measures" && rawOpen.measures) setMeasuresFolded(true);
    if (pane !== "utility" && rawOpen.utility) setUtilityBarFolded(true);
  };

  reactHostPort.useLayoutEffect(() => {
    if (revealUtilityBar && !mobile) togglePane("utility", false, setUtilityBarFolded);
  }, [revealUtilityBar]);
  reactHostPort.useLayoutEffect(() => {
    if (!interactionInput || !engagementExpanded) return;
    const body = windowBodyRef.current;
    const focusOwned = document.activeElement?.closest('[data-slot="window-engagement-overlay"]');
    setActionsFolded(true);
    if (focusOwned && body?.contains(focusOwned)) body.querySelector<HTMLElement>("[data-engagement-viewport]")?.focus({ preventScroll: true });
  }, [Boolean(interactionInput)]);
  const toolStepId = reactHostPort.useId();
  const toolStep = engagement?.sessionActive ? engagement.status?.find((row) => row.id === "engagement-step") : undefined;

  const checkResult = engagement?.status?.find((row) => row.id === "engagement-result");
  const quickOptions = engagement?.options?.filter((option) => !(engagement.sessionActive && isToolValueOption(option))) ?? [];

  reactHostPort.useLayoutEffect(() => {
    const body = windowBodyRef.current;
    if (!body) return;
    const sync = () => {
      const width = body.getBoundingClientRect().width;
      setBodyWidthPx(width);
      const quickWidth = quickActionsRef.current?.getBoundingClientRect().width ?? 0;
      if (quickWidth > 0) body.style.setProperty(windowQuickActionsWidthVar, `${Math.ceil(quickWidth)}px`);
      else body.style.removeProperty(windowQuickActionsWidthVar);
    };
    const owner = body.ownerDocument.defaultView ?? window;
    const frames = paneFrameSyncV1(sync, owner.requestAnimationFrame.bind(owner), owner.cancelAnimationFrame.bind(owner));
    const ro = new ResizeObserver(frames.schedule);
    ro.observe(body);
    if (quickActionsRef.current) ro.observe(quickActionsRef.current);
    return () => {
      ro.disconnect();
      frames.dispose();
    };
  }, [isVisible, engagementVisible, engagementExpanded, quickActionsCovered, engagement?.options?.length]);

  useShellKeydown(
    shellScope?.rootRef ?? NULL_SHELL_ROOT_REF,
    (event) => {
      if (!active || !search?.input?.onAbort) return;
      if (routeWindowSearchEscape(search, event, { chromeVisible: searchExpanded, actionActive: searchExpanded })) {
        event.preventDefault();
        event.stopPropagation();
      }
    },
  );

  const revealSearchRef = reactHostPort.useRef<() => void>(() => {});
  revealSearchRef.current = () => {
    if (interactionInput) {
      focusActiveSearchInput();
      return;
    }
    if (!searchVisible || searchExpanded) return;
    togglePane("search", false, setSearchFolded);
    queueMicrotask(() => {
      const field = windowBodyRef.current?.closest('[data-slot="window"]')?.querySelector<HTMLInputElement>('[data-slot="search"][data-active="true"] [data-slot="input"]');
      if (field && !field.disabled) field.focus({ preventScroll: true });
    });
  };
  reactHostPort.useEffect(() => {
    const body = windowBodyRef.current;
    const reveal = () => revealSearchRef.current();
    body?.addEventListener(SEARCH_LINE_REVEAL_EVENT_V1, reveal);
    return () => body?.removeEventListener(SEARCH_LINE_REVEAL_EVENT_V1, reveal);
  }, [isVisible]);

  const keybindings = useUiKeybindingsByControlId();
  const engagementKeysRef = reactHostPort.useRef<(event: KeyboardEvent) => boolean>(() => false);
  engagementKeysRef.current = (event) => {
    const root = shellScope?.rootRef.current ?? null;
    if (!active || !shellOwnsInputV1(root, event.target)) return false;
    const command = routeEngagementKey(search, event, Object.fromEntries(keybindings));
    if (command?.kind === "draft" && command.text) {
      if (!interactionInput) setSearchFolded(false);
      queueMicrotask(() => {
        const owner = windowRef.current;
        if (owner && focusActiveSearchInput(owner)) adoptSearchDraft(command.text, owner);
      });
    }
    return command !== null;
  };

  const engagementSearchRef = reactHostPort.useRef(search);
  engagementSearchRef.current = search;
  reactHostPort.useEffect(() => {
    const body = windowBodyRef.current;
    if (!body) return;
    let pressed: { x: number; y: number } | null = null;
    const down = (event: PointerEvent) => {
      const viewport = event.target instanceof Element && event.target.closest("[data-camera-json]");
      const modified = event.shiftKey || event.ctrlKey || event.altKey || event.metaKey;
      pressed = event.button === 2 && viewport && !modified && routeEngagementContext(engagementSearchRef.current, true) ? { x: event.clientX, y: event.clientY } : null;
    };
    const menu = (event: MouseEvent) => {
      if (!pressed && !(event.button === 2 && event.target instanceof Element && event.target.closest("[data-camera-json]") && routeEngagementContext(engagementSearchRef.current, true))) return;
      event.preventDefault();
      event.stopPropagation();
    };
    const up = (event: PointerEvent) => {
      if (event.button !== 2 || !pressed) return;
      if (Math.hypot(event.clientX - pressed.x, event.clientY - pressed.y) <= 4) routeEngagementContext(engagementSearchRef.current);
      setTimeout(() => (pressed = null), 0);
    };
    body.addEventListener("pointerdown", down, true);
    body.addEventListener("pointerup", up, true);
    body.addEventListener("contextmenu", menu, true);
    return () => {
      body.removeEventListener("pointerdown", down, true);
      body.removeEventListener("pointerup", up, true);
      body.removeEventListener("contextmenu", menu, true);
    };
  }, [isVisible]);

  reactHostPort.useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" || !engagementKeysRef.current(event)) return;
      event.preventDefault();
      event.stopPropagation();
    };
    document.addEventListener("keydown", onKeyDown, true);
    const unregisterEscape = registerEscapeSurfaceV1(ESCAPE_RANK_PANE_V1 - 1, (event) => engagementKeysRef.current(event));
    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
      unregisterEscape();
    };
  }, []);

  reactHostPort.useEffect(() => {
    const root = shellScope?.rootRef.current ?? null;
    if (!root) return;
    return registerEscapeSurfaceV1(ESCAPE_RANK_PANE_V1, (event) => {
      if (!active || event.defaultPrevented || isUiTypingTarget(event.target)) return false;
      if (!shellOwnsInputV1(root, event.target)) return false;
      const last = lastOpenedRef.current.last;
      const pane = last && expanded[last] ? last : windowPanePriority.find((id) => expanded[id]);
      if (!pane) return false;
      togglePane(pane, true, { engagement: setActionsFolded, search: setSearchFolded, measures: setMeasuresFolded, utility: setUtilityBarFolded }[pane]);
      return true;
    });
  }, [active, expanded.engagement, expanded.search, expanded.measures, expanded.utility]);

  /** ⌨️ What was typed into the window before the search line could take it. The line takes the focus as soon as it unfolds, so it unfolds only after the first of those keys has landed and no letter lands twice. */
  const typedAheadRef = reactHostPort.useRef("");
  const unfoldTimer = reactHostPort.useRef<ReturnType<typeof setTimeout> | null>(null);
  reactHostPort.useLayoutEffect(() => () => {
    if (unfoldTimer.current !== null) clearTimeout(unfoldTimer.current);
    unfoldTimer.current = null;
    typedAheadRef.current = "";
  }, [active, id, search?.input?.id, search?.sessionActive]);
  useShellKeydown(
    shellScope?.rootRef ?? NULL_SHELL_ROOT_REF,
    (event) => {
      const pending = typedAheadRef.current;
      if (!active || interactionInput || !search?.input || (searchExpanded && !pending)) return;
      if (!routeWindowSearchKeydown(pending ? { ...search, input: { ...search.input, value: pending } } : search, event)) return;
      event.preventDefault();
      event.stopPropagation();
      typedAheadRef.current = `${pending || (search.input.value ?? "")}${event.key}`;
      if (pending) return;
      unfoldTimer.current = setTimeout(() => {
        unfoldTimer.current = null;
        togglePane("search", false, setSearchFolded);
      });
    },
    "typing",
  );

  reactHostPort.useEffect(() => {
    const text = typedAheadRef.current;
    if (!searchExpanded || !text) return;
    typedAheadRef.current = "";
    const owner = windowRef.current;
    if (owner && focusActiveSearchInput(owner)) adoptSearchDraft(text, owner);
  }, [searchExpanded]);

  reactHostPort.useLayoutEffect(() => {
    const body = windowBodyRef.current;
    if (body && isVisible) return observeWindowPanes(body);
  }, [isVisible, engagementVisible, searchVisible, Boolean(interactionInput), measures, actionPane, utilityBar, engagementExpanded, searchExpanded, measuresExpanded, utilityExpanded, controlsWidthPx, bottomDockPx]);

  if (!isVisible) return null;

  const hasWindowControls = Boolean(onOpenInNewWindow || focusControl || onClose);
  const hasControls = hasWindowControls || controls;

  const controlsContent = hasControls && (
    <div ref={setControlsContentNode} data-dim data-slot="window-controls" data-shared-border-group="" data-shared-border-cells="" className="ml-auto flex w-max shrink-0 items-stretch">
      {controls}
      {hasWindowControls && (
        <ActionGroup id={childElementId("framework.window", id, "windowControls")}>
          {onOpenInNewWindow && <ActionGroupItem id={childElementId("framework.window", id, "windowControls", "external")} onClick={onOpenInNewWindow} icon={<ExternalLinkIcon />} text={newWindowLabel} />}
          {focusControl && (
            <ActionGroupItem
              id={childElementId("framework.window", id, "windowControls", "maximize")}
              onClick={onMaximize ?? onMinimize}
              icon={onMinimize ? <Minimize2Icon /> : <Maximize2Icon />}
              text={onMinimize ? controlsUnfocusLabel : controlsFocusLabel}
            />
          )}
          {onClose && <ActionGroupItem id={childElementId("framework.window", id, "windowControls", "close")} onClick={onClose} icon={<CloseIcon />} text={closeLabel} />}
        </ActionGroup>
      )}
    </div>
  );

  return (
    <SurfaceScope level={level} fill={owner?.fill ?? "surface"}>
      <GhostRegionShell
        ref={windowRef}
        id={id}
        data-slot="window"
        data-level={level}
        data-elevation-root=""
        data-shared-border-frame={hostedByFrame ? undefined : ""}
        data-shared-border-edges={hostedByFrame ? undefined : "top right bottom left"}
        data-active={active ? "true" : undefined}
        onDoubleClick={onDoubleClick}
        onPointerDownCapture={() => onActivate?.()}
        className={cn(
          "relative flex w-full min-w-0 flex-col overflow-hidden",
          fill ? "h-full min-h-0" : "h-auto max-h-full self-start",
          bgClass,
          getLevelZClass("window"),
          loadingBorderStateClass(loading) || waitingBorderStateClass(waiting),
          className,
        )}
      >
        {hasControls ? (
          <div
            data-slot="window-controls-anchor"
            className={cn("z-panel flex min-w-0 items-stretch", controlsOwnRow ? "w-full shrink-0 overflow-x-auto overflow-y-hidden" : "absolute top-0 right-0")}
          >
            {controlsContent}
          </div>
        ) : null}
        <div ref={windowBodyRef} data-slot="window-body" className={cn("relative flex min-w-0 flex-col overflow-clip", fill ? "min-h-0 flex-1" : "h-auto shrink-0")}>
          <PaneHost className={cn("flex min-w-0 flex-col", fill ? "min-h-0 flex-1" : undefined)}>{mobile && searchVisible ? <div data-slot="window-mobile-content" className={cn("relative min-w-0", fill && "min-h-0 flex-1")} style={{ marginBlockStart: "calc(var(--chip-row-height) + var(--window-frame-top-clearance, 0px))" }}>{error ? <DefaultErrorDisplay error={error} /> : loading && skeleton ? skeleton : children}</div> : error ? <DefaultErrorDisplay error={error} /> : loading && skeleton ? skeleton : children}</PaneHost>
          {engagementVisible || interactionInput ? (
            <WindowToolBand engagement={engagementExpanded ? undefined : engagement} result={engagementExpanded ? undefined : checkResult?.content}>
              {interactionInput ? (
                <div data-slot="window-interaction-line" data-shared-border-cell="" className="min-w-0 shrink-0">
                  <Search key={interactionInput.input?.id} {...interactionInput} active={active} focusOnActivate={false} describedBy={toolStep ? toolStepId : undefined} />
                </div>
              ) : null}
            </WindowToolBand>
          ) : null}
          {measures ? (
            <Pane
              id={childElementId("framework.window", id, "measures")}
              overlaySlot="window-measures-overlay"
              compactToggle={compactToggle}
              hostRef={windowBodyRef}
              anchor="top-right"
              blockEndReserve={topPaneReserve}
              inlineEdgeReservePx={controlsWidthPx}
              icon={WINDOW_PANE_MEASURES_ICON}
              label={windowOptionsLabel}
              folded={!measuresExpanded}
              onFoldToggle={() => togglePane("measures", measuresExpanded, setMeasuresFolded)}
              toggleId={childElementId("framework.window", id, "measures", measuresExpanded ? "fold" : "unfold")}
              size={measuresSize}
              onSizeChange={setMeasuresWidthPx}
              minSize={windowMeasuresMinWidthPx}
              maxSize={measuresMaxWidthPx}
              onResizeActiveChange={setMeasuresResizeLeftActive}
              stackSlot="window-measures-stack"
              bodySlot="window-measures-body"
              bodyClassName={windowMeasuresBodyClass}
              stackClassName="relative"
              stackDataAttrs={{ "data-level": "pane", "data-folded": measuresExpanded ? undefined : "true", "data-shared-border-state": measuresResizeLeftActive ? "active" : undefined }}
              dimWhenOpen
            >
              {measures}
            </Pane>
          ) : null}
          {engagementVisible && !engagementExpanded && !quickActionsCovered && quickOptions.length ? (
            <div
              ref={quickActionsRef}
              data-slot="window-engagement-quick-actions"
              data-safe-area-block={quickActionsSafeArea.blockPx || undefined}
              data-safe-area-inline={quickActionsSafeArea.inlinePx || undefined}
              className={cn("pointer-events-auto absolute flex min-w-0 items-stretch", getLevelZClass("pane"))}
              style={chromePanelSafeAreaStyle("top-left", quickActionsSafeArea, { block: "var(--chip-row-height)", inline: "0px" })}
            >
              <ActionGroup id={childElementId("framework.window", id, "engagement", "quick")} data-shared-border-edges="right bottom left">
                {quickOptions.map((option) => (
                  <ActionGroupItem key={option.id} id={option.id} icon={compactControlText(option.icon).icon} text={typeof option.label === "string" && !isTextControlIcon(option.icon) ? option.label : undefined} aria-pressed={option.pressed} data-state={option.pressed === undefined ? undefined : option.pressed ? "on" : "off"} className={cn(option.pressed && interactiveActiveFillClass)} onClick={option.onPress} disabled={option.disabled} {...compactControlName(compactControlText(option.icon).name)} />
                ))}
              </ActionGroup>
            </div>
          ) : null}
          {engagementVisible ? (
            <Pane
              id={childElementId("framework.window", id, "engagement")}
              overlaySlot="window-engagement-overlay"
              hostRef={windowBodyRef}
              compactToggle={compactToggle}
              anchor="top-left"
              blockEndReserve={topPaneReserve}
              icon={WINDOW_PANE_ACTIONS_ICON}
              label={actionLabel}
              folded={!engagementExpanded}
              onFoldToggle={() => togglePane("engagement", engagementExpanded, setActionsFolded)}
              toggleId={childElementId("framework.window", id, "engagement", "toggle")}
              stackSlot="window-engagement-zone"
              bodySlot="window-engagement-body"
              bodyClassName={windowEngagementBodyClass}
              className={!engagementExpanded && !quickActionsCovered && engagement?.options?.length ? "min-w-[var(--window-quick-actions-width,0px)]" : undefined}
              stackClassName={!engagementExpanded && !quickActionsCovered && engagement?.options?.length ? "w-full" : undefined}
              stackDataAttrs={{ "data-pane-chip-fill": !engagementExpanded && !quickActionsCovered && engagement?.options?.length ? "true" : undefined }}
              dimWhenOpen
            >
              {engagement ? <Engagement {...engagement} /> : null}
              {actionPane}
            </Pane>
          ) : null}
          {search && searchVisible ? (
            <Pane
              id={childElementId("framework.window", id, "search")}
              overlaySlot="window-search-overlay"
              compactToggle={compactToggle}
              inlineEdgeReservePx={controlsWidthPx}
              hostRef={windowBodyRef}
              anchor="top-middle"
              blockEndReserve={topPaneReserve}
              icon={WINDOW_PANE_SEARCH_ICON}
              label={searchLabel}
              folded={!searchExpanded}
              onFoldToggle={() => {
                togglePane("search", searchExpanded, setSearchFolded);
                if (!searchExpanded && search.input) queueMicrotask(() => windowRef.current && focusActiveSearchInput(windowRef.current));
              }}
              toggleId={childElementId("framework.window", id, "search", "toggle")}
              stackSlot="window-search-zone"
              bodySlot="window-search-body"
              bodyClassName={windowEngagementBodyClass}
              dimWhenOpen
            >
              <Search key={search?.input?.id} {...search} active={searchExpanded} />
            </Pane>
          ) : null}
          <Pane
            id={childElementId("framework.window", id, "utilityBar")}
            overlaySlot="utility-bar-overlay"
            hostRef={windowBodyRef}
            anchor="bottom-left"
            icon={WINDOW_PANE_UTILITIES_ICON}
            label={utilitiesLabel}
            folded={!utilityExpanded}
            toggleDisabled={!utilityBar}
            onFoldToggle={() => togglePane("utility", utilityExpanded, setUtilityBarFolded)}
            toggleId={childElementId("framework.window", id, "utilityBar", utilityExpanded ? "fold" : "unfold")}
            stackSlot="utility-bar"
            bodySlot="utility-bar-body"
            bodyClassName={utilityBarBodyClass}
            stackDataAttrs={{ "data-level": "pane", "data-folded": utilityExpanded ? undefined : "true" }}
            dimWhenOpen={Boolean(utilityBar)}
          >
            {utilityBar}
          </Pane>
          <div id={toolStepId} data-slot="window-tool-announcement" role="status" aria-live="polite" aria-atomic="true" className="sr-only">
            {toolStep?.content}
          </div>
          <div data-slot="window-result-announcement" role="status" aria-live="polite" aria-atomic="true" className="sr-only">
            {checkResult?.content}
          </div>
        </div>
      </GhostRegionShell>
    </SurfaceScope>
  );
};

export { Window };

// #endregion 🌊️Window
