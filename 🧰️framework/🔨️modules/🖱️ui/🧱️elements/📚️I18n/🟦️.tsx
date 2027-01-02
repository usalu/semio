// #region Header
// framework/ui/elements/core/📚️I18n/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// Licensed under LGPL-3.0-or-later.
// #endregion Header

// #region Adapters
import { type ShellLocale, type ShellTerminology } from "@semio-tech/framework-manifest/generated/ui-axes";
import type { UiMapLabels } from "../../🌐️i18n/🗺️map/🟦️.ts";
// #endregion Adapters

// #region I18n
export type UiLocale = ShellLocale;

/** 🪁️ Label pair resolved by the active driver's `labelTier` axis. */
export type UiLabelPair = { readonly normal: string; readonly beginner: string };

/** 🍃️ Translation leaf with optional manual and tutorial metadata. */
export type UiLabelValue = {
  readonly label: UiLabelPair;
  readonly manual?: string;
  readonly tutorial?: string;
};

function uiLabelTierText(value: unknown, tier: keyof UiLabelPair): string | undefined {
  if (!value || typeof value !== "object") return undefined;
  const tiers = value as Readonly<Record<string, unknown>>;
  const picked = (tier === "beginner" ? (["beginner", "normal"] as const) : (["normal", "beginner"] as const)).find((candidate) => tiers[candidate] !== undefined);
  return picked === undefined ? undefined : String(tiers[picked]);
}

/** 🏷️ The text of a raw translation value at a label tier — a string, `{ label: string }`,
 * `{ label: { normal, beginner } }` or `{ normal, beginner }` — preferring `tier` and falling back to the
 * other tier; `undefined` for anything else. Pure: the tier is the caller's (the chrome passes its driver's). */
export function resolveUiLabel(value: unknown, tier: keyof UiLabelPair): string | undefined {
  if (typeof value === "string") return value;
  if (!value || typeof value !== "object") return undefined;
  const label = (value as Readonly<Record<string, unknown>>).label;
  if (typeof label === "string") return label;
  return uiLabelTierText(label, tier) ?? uiLabelTierText(value, tier);
}

/** 🎀️ Ribbon collection ids for ribbon collection toggles. */
export type UiRibbonParentCategory =
  | "history"
  | "hand"
  | "selection"
  | "lasso"
  | "filter"
  | "open"
  | "save"
  | "transfer"
  | "transform"
  | "create"
  | "view"
  | "actions"
  | "settings"
  | "methods"
  | "mode"
  | "targets"
  | "export"
  | "tools"
  | "utilities"
  | "sync";

/** 🎗️ Runtime enumeration of {@link UiRibbonParentCategory} in taxonomy order — for grouping/sorting menu rows by category at runtime. */
export const UI_RIBBON_PARENT_CATEGORIES: readonly UiRibbonParentCategory[] = [
  "history",
  "hand",
  "selection",
  "lasso",
  "filter",
  "open",
  "save",
  "transfer",
  "transform",
  "create",
  "view",
  "actions",
  "settings",
  "methods",
  "mode",
  "targets",
  "export",
  "tools",
  "utilities",
  "sync",
];

export type UiRibbonParentEntries = { readonly [K in UiRibbonParentCategory]: UiLabelValue };

export type DeepUiTranslationKeys<T, Prefix extends string = ""> = T extends UiLabelValue
  ? Prefix extends ""
    ? never
    : Prefix | (T extends { readonly description: UiLabelValue } ? `${Prefix}.description` : never)
  : T extends string
    ? Prefix extends ""
      ? never
      : Prefix
    : T extends number | boolean | null | undefined
      ? never
      : T extends readonly unknown[]
        ? never
        : {
            [K in keyof T & string]: DeepUiTranslationKeys<T[K], Prefix extends "" ? K : `${Prefix}.${K}`>;
          }[keyof T & string];

/** 🧬️ Domain-neutral chrome translation tree (settings, tooltip, `ui.*`). */
export type UiTranslationSchema = {
  readonly ui: {
    readonly nav: {
      readonly back: UiLabelValue;
      readonly forward: UiLabelValue;
      readonly up: UiLabelValue;
    };
    readonly search: {
      readonly toggle: UiLabelValue;
      readonly close: UiLabelValue;
      readonly title: UiLabelValue;
      readonly description: UiLabelValue;
      readonly placeholder: UiLabelValue;
      readonly empty: UiLabelValue;
      readonly category: {
        readonly panels: UiLabelValue;
        readonly windows: UiLabelValue;
        readonly catalogue: UiLabelValue;
        /** 🏠️ Search category naming the embedding host application — still a static dictionary slot
         * (not read from the host plugin's own manifest `AppDefinition.label`) because the app that
         * lookup needs (`ShellHost/🟦️.tsx`'s `hostApp`) is itself unresolvable today: see
         * `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️29/STUBS-AND-PLACEHOLDERS-COMPLETION/📓️hostapp-label-layering.md`
         * for the exact blocking bug and the `AppDefinition.hostRole` field this needs first. */
        readonly hostApp: UiLabelValue;
        readonly navigation: UiLabelValue;
      };
    };
    readonly palette: {
      readonly undo: UiLabelValue;
      readonly redo: UiLabelValue;
      readonly goHome: UiLabelValue;
      readonly spawnPrefix: UiLabelValue;
    };
    /** ✏️ The polite refusal of the framework `focusRowControl` verb, for a row that holds no cell to type into. */
    readonly rowControlFocus: {
      readonly refused: UiLabelValue;
    };
    /** 🎯️ The polite announcements of the framework `focusWindow` verb; `{{name}}` is the window kind label, `{{device}}` the presented device. */
    readonly windowFocus: {
      readonly raised: UiLabelValue;
      readonly opened: UiLabelValue;
      readonly refused: UiLabelValue;
      readonly unavailable: UiLabelValue;
      readonly device: {
        readonly desktop: UiLabelValue;
        readonly mobile: UiLabelValue;
        readonly tablet: UiLabelValue;
      };
    };
    readonly panel: {
      readonly artifact: UiLabelValue;
      readonly catalogue: UiLabelValue;
      readonly inspection: UiLabelValue;
      readonly parameters: UiLabelValue;
      readonly artifactEmpty: UiLabelValue;
      readonly sync: UiLabelValue;
      readonly actions: UiLabelValue;
      readonly history: UiLabelValue;
    };
    readonly tree: {
      readonly drag: {
        readonly sort: UiLabelValue;
        readonly sortTarget: UiLabelValue;
        readonly transfer: UiLabelValue;
        readonly transferTarget: UiLabelValue;
      };
      readonly tabGroups: UiLabelValue;
      readonly previousBranch: UiLabelValue;
      readonly nextBranch: UiLabelValue;
      readonly tabsEarlier: UiLabelValue;
      readonly tabsAll: UiLabelValue;
      readonly tabsLater: UiLabelValue;
    };
    readonly find: {
      readonly toggle: UiLabelValue;
      readonly title: UiLabelValue;
      readonly description: UiLabelValue;
      readonly placeholder: UiLabelValue;
      readonly empty: UiLabelValue;
    };
    readonly fullscreen: {
      readonly toggle: UiLabelValue;
      readonly exit: UiLabelValue;
    };
    readonly mobilePanel: {
      readonly toggle: UiLabelValue;
      readonly app: UiLabelValue;
    };
    readonly panelToggle: {
      readonly topLeft: UiLabelValue;
      readonly topRight: UiLabelValue;
      readonly bottomLeft: UiLabelValue;
      readonly bottomRight: UiLabelValue;
      readonly display: UiLabelValue;
      readonly command: UiLabelValue;
      readonly tool: UiLabelValue;
      readonly overview: UiLabelValue;
      readonly workbench: UiLabelValue;
      readonly details: UiLabelValue;
      readonly settings: UiLabelValue;
      readonly chat: UiLabelValue;
      readonly plugins: UiLabelValue;
      readonly taskManager: UiLabelValue;
    };
    readonly display: {
      readonly tab: {
        readonly windows: UiLabelValue;
        readonly layout: UiLabelValue;
      };
      readonly saveLayout: UiLabelValue;
      readonly saveLayoutPlaceholder: UiLabelValue;
      readonly saveCurrentLayout: UiLabelValue;
      readonly deleteLayout: UiLabelValue;
      readonly emptyShell: UiLabelValue;
      readonly layouts: UiLabelValue;
      readonly saved: UiLabelValue;
      readonly unavailable: UiLabelValue;
    };
    readonly projection: {
      readonly parallel: UiLabelValue;
      readonly orthographic: UiLabelValue;
      readonly axonometric: UiLabelValue;
      readonly axonometricIsometric: UiLabelValue;
      readonly axonometricDimetric: UiLabelValue;
      readonly axonometricTrimetric: UiLabelValue;
      readonly oblique: UiLabelValue;
      readonly obliqueCabinet: UiLabelValue;
      readonly obliqueCavalier: UiLabelValue;
      readonly obliqueMilitary: UiLabelValue;
      readonly perspective: UiLabelValue;
      readonly onePoint: UiLabelValue;
      readonly twoPoint: UiLabelValue;
      readonly threePoint: UiLabelValue;
      readonly curvilinear: UiLabelValue;
      readonly curvilinearFisheye: UiLabelValue;
      readonly curvilinearPanini: UiLabelValue;
      readonly viewPlan: UiLabelValue;
      readonly viewTop: UiLabelValue;
      readonly viewBottom: UiLabelValue;
      readonly viewFront: UiLabelValue;
      readonly viewBack: UiLabelValue;
      readonly viewLeft: UiLabelValue;
      readonly viewRight: UiLabelValue;
      readonly free: UiLabelValue;
    };
    readonly settings: {
      readonly tab: {
        readonly general: UiLabelValue;
        readonly driver: UiLabelValue;
        readonly app: UiLabelValue;
        readonly appearance: UiLabelValue;
        readonly layout: UiLabelValue;
        readonly language: UiLabelValue;
        readonly terminology: UiLabelValue;
        readonly operationRevealDelay: UiLabelValue & { readonly description: UiLabelValue };
        readonly theme: UiLabelValue;
        readonly keybindings: UiLabelValue;
      };
      readonly appearance: {
        readonly light: UiLabelValue;
        readonly dark: UiLabelValue;
        readonly system: UiLabelValue;
      };
      readonly language: {
        readonly en: UiLabelValue;
        readonly de: UiLabelValue;
      };
      readonly terminology: {
        readonly native: UiLabelValue;
        readonly reuse: UiLabelValue;
      };
      readonly app: {
        readonly name: UiLabelValue;
        readonly id: UiLabelValue;
        readonly controller: UiLabelValue;
        readonly plugin: UiLabelValue;
      };
      readonly theme: {
        readonly select: UiLabelValue;
        readonly save: UiLabelValue;
        readonly savePlaceholder: UiLabelValue;
        readonly reset: UiLabelValue;
        readonly export: UiLabelValue;
        readonly import: UiLabelValue;
        readonly delete: UiLabelValue;
        readonly colors: UiLabelValue;
        readonly spacing: UiLabelValue;
        readonly fonts: UiLabelValue;
        readonly strokes: UiLabelValue;
        readonly radii: UiLabelValue;
        readonly opacities: UiLabelValue;
        readonly metrics: UiLabelValue;
        readonly appearances: UiLabelValue;
        readonly dirty: UiLabelValue;
        readonly appearance: {
          readonly light: UiLabelValue;
          readonly dark: UiLabelValue;
        };
        readonly group: {
          readonly board: UiLabelValue;
          readonly map: UiLabelValue;
          readonly canvas: UiLabelValue;
          readonly chrome: UiLabelValue;
          readonly outcome: UiLabelValue;
          readonly diagram: UiLabelValue;
        };
        /** ♿️ Live WCAG 2.2 contrast verdict for a USER-customized appearance paint, measured against
         * that appearance's own foreground. The generated default palette is asserted ≥ AA by
         * `🎨️styling/🧪️tests/🧪️levels-oklabmix/🟦️.ts`; an arbitrary custom theme has no such gate, so the
         * editor says the ratio out loud instead of letting a sub-AA pair be saved silently. */
        readonly contrast: {
          readonly label: UiLabelValue;
          readonly aaa: UiLabelValue;
          readonly aa: UiLabelValue;
          readonly aaLarge: UiLabelValue;
          readonly fail: UiLabelValue;
          /** ⚠️ Inline warning under a sub-AA paint: `{{ratio}}` is the measured ratio and `{{minimum}}`
           * the WCAG AA body-text floor, both already formatted in the active locale; `{{counterpart}}` is
           * the other paint of the failing text-on-surface pair. */
          readonly warning: UiLabelValue;
        };
      };
      readonly unavailable: UiLabelValue;
      readonly resetDock: UiLabelValue;
    };
    /** 🔌️ Plugin panel (bottom-right dock, next to Settings/Theme): install/uninstall/reload for the
     * dev `PluginSource`'s registry — see `createFrameworkPluginsPanelTabs`. */
    readonly plugins: {
      readonly status: {
        readonly available: UiLabelValue;
        readonly installing: UiLabelValue;
        readonly loaded: UiLabelValue;
        readonly failed: UiLabelValue;
        readonly reloading: UiLabelValue;
      };
      readonly action: {
        readonly install: UiLabelValue;
        readonly uninstall: UiLabelValue;
        readonly reload: UiLabelValue;
      };
      readonly waitingForHost: UiLabelValue;
      readonly unavailable: UiLabelValue;
      readonly source: UiLabelValue;
      /** 🛒️ The Marketplace panel tab and its extension-install section (`createFrameworkMarketplacePanelTab`). */
      readonly extensions: UiLabelValue;
      readonly marketplace: UiLabelValue;
      readonly marketplaceUnavailable: UiLabelValue;
      readonly groups: UiLabelValue;
      readonly loadGroup: UiLabelValue;
      readonly unloadGroup: UiLabelValue;
      readonly cancelGroup: UiLabelValue;
      readonly refreshGroups: UiLabelValue;
      readonly refreshingGroups: UiLabelValue;
      readonly refreshGroupsFailed: UiLabelValue;
      readonly refreshGroupsComplete: UiLabelValue;
      readonly groupProgress: UiLabelValue;
      readonly groupComplete: UiLabelValue;
      readonly groupPartial: UiLabelValue;
      readonly groupRefused: UiLabelValue;
      readonly groupFailed: UiLabelValue;
      readonly groupCancelled: UiLabelValue;
      readonly extension: {
        readonly enabled: UiLabelValue;
        readonly disabled: UiLabelValue;
        readonly enable: UiLabelValue;
        readonly disable: UiLabelValue;
        readonly install: UiLabelValue;
        readonly fromUrl: UiLabelValue;
        readonly installFromUrl: UiLabelValue;
        readonly urlPrompt: UiLabelValue;
        readonly fromFile: UiLabelValue;
        readonly installFromFile: UiLabelValue;
      };
      /** 🩺️ Crash / quarantine recovery affordances (`PluginRecoveryPanel`, twin of `ui_wgpu::ui_recovery_panel`). */
      readonly recovery: {
        readonly title: UiLabelValue;
        readonly startTitle: UiLabelValue;
        readonly startFailed: UiLabelValue;
        readonly reloadPage: UiLabelValue;
        readonly crashed: UiLabelValue;
        readonly quarantined: UiLabelValue;
        readonly restartPlugin: UiLabelValue;
        readonly disablePlugin: UiLabelValue;
      };
    };
    readonly numberInput: { readonly automatic: UiLabelValue };
    readonly commandCategory: {
      readonly help: UiLabelValue;
      readonly view: UiLabelValue;
      readonly artifact: UiLabelValue;
      readonly document: UiLabelValue;
      readonly transfer: UiLabelValue;
      readonly history: UiLabelValue;
      readonly edit: UiLabelValue;
    };
    readonly command: {
      readonly introduceApp: UiLabelValue;
      readonly playTutorial: UiLabelValue;
      readonly recordTutorial: UiLabelValue;
      readonly setAppearance: UiLabelValue;
      readonly setTheme: UiLabelValue;
      readonly others: UiLabelValue;
      readonly setLayout: UiLabelValue;
      readonly setLocale: UiLabelValue;
      readonly setTerminology: UiLabelValue;
      readonly setDriver: UiLabelValue;
      readonly openTaskManager: UiLabelValue;
      readonly openHub: UiLabelValue;
      readonly exportDocument: UiLabelValue;
      readonly importDocument: UiLabelValue;
    };
    /** 🧭️ Labels for `noteShellCommand`'s shell-chrome commandIds (dock drag, window resize/rearrange/
     * activate/close/split/open-in-new-window, panel toggle/tab) — logged into the plugin's session-only command-history panel. */
    readonly shellCommand: {
      readonly dockMove: UiLabelValue;
      readonly windowResize: UiLabelValue;
      readonly windowMove: UiLabelValue;
      readonly windowActivate: UiLabelValue;
      readonly windowClose: UiLabelValue;
      readonly windowSplit: UiLabelValue;
      readonly windowOpenInNewWindow: UiLabelValue;
      readonly panelToggle: UiLabelValue;
      readonly panelTab: UiLabelValue;
    };
    readonly ribbon: {
      readonly group: {
        readonly parent: UiLabelValue;
      };
      readonly parent: UiRibbonParentEntries;
    };
    readonly selection: {
      readonly method: UiLabelValue;
      readonly mode: UiLabelValue;
      readonly rectangle: UiLabelValue;
      readonly lasso: UiLabelValue;
      readonly selective: UiLabelValue;
      readonly additive: UiLabelValue;
      readonly subtractive: UiLabelValue;
      readonly invertive: UiLabelValue;
    };
    /** 🚥️ Accessible status vocabulary for a window whose body stayed empty because its plugin
     * instance faulted — one entry per `WindowFaultClass`, so the shell names the discriminated
     * cause the plugin runtime already put in `Fault.code` instead of rendering a blank surface. */
    readonly windowFault: {
      readonly title: UiLabelValue;
      readonly abiMismatch: UiLabelValue;
      readonly interactiveCeiling: UiLabelValue;
      readonly clock: UiLabelValue;
      readonly pluginInternal: UiLabelValue;
      readonly installFailed: UiLabelValue;
      readonly unknown: UiLabelValue;
    };
    readonly common: {
      readonly routeNotFound: UiLabelValue;
      readonly mixedValues: UiLabelValue;
      readonly name: UiLabelValue;
      readonly save: UiLabelValue;
      readonly delete: UiLabelValue;
      readonly loading: UiLabelValue;
      readonly loadingPlugins: UiLabelValue;
      readonly renderError: UiLabelValue;
      readonly noPluginsLoaded: UiLabelValue;
      /** 🚑️ The app instance died with its worker and the shell could not rebuild it — the user has
       * to reload. Never shown for a loss the shell recovered from on its own. */
      readonly workerLost: UiLabelValue;
      readonly missingWindow: UiLabelValue;
      readonly home: UiLabelValue;
      readonly backToWorkflow: UiLabelValue;
      readonly execute: UiLabelValue;
      readonly reset: UiLabelValue;
      readonly checkFields: UiLabelValue;
      readonly windowOptions: UiLabelValue;
      readonly focus: UiLabelValue;
      readonly unfocus: UiLabelValue;
      readonly example: UiLabelValue;
      readonly noExample: UiLabelValue;
      readonly loadingSurface: UiLabelValue;
      readonly loadingSurfaceStalled: UiLabelValue;
      readonly loadingSurfaceFailed: UiLabelValue;
      readonly loadingSurfaceCancelled: UiLabelValue;
      readonly restartSurfaceLoading: UiLabelValue;
      readonly unknownComponent: UiLabelValue;
      readonly extensionUnavailable: UiLabelValue;
      readonly select: UiLabelValue;
      readonly commandPalette: UiLabelValue;
      readonly searchForCommand: UiLabelValue;
      readonly find: UiLabelValue;
      readonly noData: UiLabelValue;
      readonly noFileSystemNodes: UiLabelValue;
      readonly selectTarget: UiLabelValue;
      readonly selectOption: UiLabelValue;
      readonly noOptionsFound: UiLabelValue;
      readonly close: UiLabelValue;
      readonly newWindow: UiLabelValue;
      readonly minimize: UiLabelValue;
      readonly maximize: UiLabelValue;
      readonly action: UiLabelValue;
      readonly actions: UiLabelValue;
      readonly utilities: UiLabelValue;
      readonly retry: UiLabelValue;
      readonly somethingWentWrong: UiLabelValue;
      readonly editExactValue: UiLabelValue;
      readonly importFile: UiLabelValue;
      readonly chooseFile: UiLabelValue;
      readonly previousMonth: UiLabelValue;
      readonly nextMonth: UiLabelValue;
      readonly colours: UiLabelValue;
      readonly noFileChosen: UiLabelValue;
      readonly clear: UiLabelValue;
      readonly collapse: UiLabelValue;
      readonly expand: UiLabelValue;
      readonly cancel: UiLabelValue;
      readonly error: UiLabelValue;
    };
    readonly window: {
      readonly close: UiLabelValue;
      readonly focus: UiLabelValue;
      readonly unfocus: UiLabelValue;
      readonly newWindow: UiLabelValue;
      readonly tabs: UiLabelValue;
    };
    readonly contextMenu: {
      /** 🗂️ Label of the overflow submenu `organizeContextMenu`/`organize_context_menu` folds surplus
       * category groups into (`menu.group.more`) — the one group row whose id is deliberately NOT a
       * `UiRibbonParentCategory`, so it has no `ui.ribbon.parent.*` entry to resolve through. */
      readonly more: UiLabelValue;
      readonly select: UiLabelValue;
      readonly deselect: UiLabelValue;
      readonly selectAll: UiLabelValue;
      readonly clearSelection: UiLabelValue;
      readonly selectSameKind: UiLabelValue;
      readonly duplicate: UiLabelValue;
      readonly delete: UiLabelValue;
      readonly zoomToSelection: UiLabelValue;
      readonly focusZoom: UiLabelValue;
      readonly openSource: UiLabelValue;
      readonly fitWorld: UiLabelValue;
      readonly cut: UiLabelValue;
      readonly copy: UiLabelValue;
      readonly paste: UiLabelValue;
      readonly rename: UiLabelValue;
      readonly formatDocument: UiLabelValue;
      readonly lintDocument: UiLabelValue;
      readonly suggestCompletions: UiLabelValue;
      readonly selectToken: UiLabelValue;
      readonly selectLine: UiLabelValue;
      readonly hide: UiLabelValue;
      readonly show: UiLabelValue;
      readonly lock: UiLabelValue;
      readonly unlock: UiLabelValue;
    };
    /** 🕸️ The node-graph editor's own assistive-technology vocabulary. `🕸️Diagram` renders an
     * `application`-role canvas, which by ARIA contract means the widget handles its OWN arrow/Enter
     * keys — so it has to be able to SAY what those keys do, in every locale. */
    readonly diagram: {
      readonly label: UiLabelValue;
      readonly roleDescription: UiLabelValue;
      readonly keyboardHelp: UiLabelValue;
      readonly nodes: UiLabelValue;
      readonly edges: UiLabelValue;
      readonly empty: UiLabelValue;
      /** ⌨️ Live-region sentences spoken after a keyboard step; `{{node}}` is the node's label,
       * `{{position}}`/`{{count}}` its reading-order position among all nodes or the selection size. */
      readonly focusedNode: UiLabelValue;
      readonly selectedNode: UiLabelValue;
      readonly deselectedNode: UiLabelValue;
      readonly selectionCleared: UiLabelValue;
    };
    readonly map: UiMapLabels;
    readonly host: {
      readonly boardSurface: UiLabelValue;
      readonly boardOutline: UiLabelValue;
      readonly boardOutlineHint: UiLabelValue;
      readonly boardSnapshotRefused: UiLabelValue;
      readonly emptyScene: UiLabelValue;
      readonly diffProgress: UiLabelValue;
      readonly diffCancelled: UiLabelValue;
      readonly diffRetry: UiLabelValue;
      readonly diffBudgetExhausted: UiLabelValue;
      readonly diffInvalidText: UiLabelValue;
      readonly viewport3d: UiLabelValue;
      readonly canvas2d: UiLabelValue;
      readonly emptyDrawing: UiLabelValue;
      readonly textInputKept: UiLabelValue;
      readonly textInputTooLong: UiLabelValue;
      readonly textInputLate: UiLabelValue;
      readonly textInputDiscard: UiLabelValue;
      readonly textInputRetry: UiLabelValue;
      readonly textInputResume: UiLabelValue;
      readonly textInputCopy: UiLabelValue;
      readonly textInputCopied: UiLabelValue;
      readonly textInputCopyFailed: UiLabelValue;
      readonly gestureBar: UiLabelValue;
      readonly gestureAdd: UiLabelValue;
      readonly gestureClear: UiLabelValue;
      readonly inputDraftConflict: UiLabelValue;
      readonly inputDraftDiscard: UiLabelValue;
      readonly inputRefused: UiLabelValue;
      readonly recentColor: UiLabelValue;
      readonly colourAlphaDropped: UiLabelValue;
      readonly colourArea: UiLabelValue;
      readonly colourBlackness: UiLabelValue;
      readonly colourBlue: UiLabelValue;
      readonly colourBrightness: UiLabelValue;
      readonly colourChroma: UiLabelValue;
      readonly colourContrast: UiLabelValue;
      readonly colourCyan: UiLabelValue;
      readonly colourGreen: UiLabelValue;
      readonly colourHarmony: UiLabelValue;
      readonly colourHue: UiLabelValue;
      readonly colourKey: UiLabelValue;
      readonly colourLabA: UiLabelValue;
      readonly colourLabB: UiLabelValue;
      readonly colourLightness: UiLabelValue;
      readonly colourMagenta: UiLabelValue;
      readonly colourModel: UiLabelValue;
      readonly colourOutOfGamut: UiLabelValue;
      readonly colourPalette: UiLabelValue;
      readonly colourRed: UiLabelValue;
      readonly colourSaturation: UiLabelValue;
      readonly colourText: UiLabelValue;
      readonly colourUnreadable: UiLabelValue;
      readonly colourWhiteness: UiLabelValue;
      readonly colourYellow: UiLabelValue;
      readonly contrastAaGraphics: UiLabelValue;
      readonly contrastAaLarge: UiLabelValue;
      readonly contrastAaNormal: UiLabelValue;
      readonly contrastAaaLarge: UiLabelValue;
      readonly contrastAaaNormal: UiLabelValue;
      readonly contrastAgainst: UiLabelValue;
      readonly contrastFail: UiLabelValue;
      readonly contrastFix: UiLabelValue;
      readonly contrastNoFix: UiLabelValue;
      readonly contrastPass: UiLabelValue;
      readonly contrastRatio: UiLabelValue;
      readonly harmonyAnalogous: UiLabelValue;
      readonly harmonyComplementary: UiLabelValue;
      readonly harmonyMonochromatic: UiLabelValue;
      readonly harmonySplit: UiLabelValue;
      readonly harmonyTetradic: UiLabelValue;
      readonly harmonyTriadic: UiLabelValue;
      readonly screenEyedropper: UiLabelValue;
      readonly screenEyedropperRefused: UiLabelValue;
      readonly colourHex: UiLabelValue;
      readonly colourHexRefused: UiLabelValue;
      readonly fileLimit: UiLabelValue;
      readonly fileTooLarge: UiLabelValue;
      readonly fileProgress: UiLabelValue;
      readonly fileAdded: UiLabelValue;
      readonly fileFailed: UiLabelValue;
      readonly fileCancelled: UiLabelValue;
      readonly fileCancelling: UiLabelValue;
      readonly fileRemove: UiLabelValue;
      readonly fileCancel: UiLabelValue;
      readonly documentColor: UiLabelValue;
      readonly sourceTextTooLong: UiLabelValue;
      /** 📊️ The polite status under a windowed table: which of its rows are materialised. */
      readonly tableRowRange: UiLabelValue;
      readonly preview: UiLabelValue;
      readonly sourceAvailable: UiLabelValue;
      readonly blockImage: UiLabelValue;
      readonly blockTable: UiLabelValue;
      readonly blockMath: UiLabelValue;
      readonly blockInk: UiLabelValue;
      readonly blockGroup: UiLabelValue;
      readonly blockText: UiLabelValue;
      readonly treeSearch: UiLabelValue;
      readonly treeSearchNone: UiLabelValue;
      readonly treeSearchCount: UiLabelValue;
      readonly treeRename: UiLabelValue;
      readonly checkingPlacement: UiLabelValue;
      readonly noPlacement: UiLabelValue;
      readonly canvasUnavailable: UiLabelValue;
      readonly rendering: UiLabelValue;
      readonly iconRenderFailed: UiLabelValue;
      readonly iconRenderCancelled: UiLabelValue;
      readonly iconRenderApproximation: UiLabelValue;
      readonly iconRenderNativeBoreFallback: UiLabelValue;
      readonly iconRenderTextureMaskApproximation: UiLabelValue;
      readonly documentPlaceholder: UiLabelValue;
      readonly languageDocument: UiLabelValue;
      readonly sourcePage: UiLabelValue;
      readonly sourceDraftTooLarge: UiLabelValue;
      readonly iconShot: UiLabelValue;
      readonly drawingView: UiLabelValue;
      readonly drawingViewHelp: UiLabelValue;
      readonly drawingViewControls: UiLabelValue;
      readonly zoomIn: UiLabelValue;
      readonly zoomOut: UiLabelValue;
      readonly zoomFit: UiLabelValue;
      readonly zoomActual: UiLabelValue;
      readonly transparentExport: UiLabelValue;
      readonly checkerboard: UiLabelValue;
      readonly projection: UiLabelValue;
      readonly frameVisible: UiLabelValue;
      readonly perspective: UiLabelValue;
      readonly orthographic: UiLabelValue;
    };
    readonly docs: {
      readonly navigation: {
        readonly previous: UiLabelValue;
        readonly next: UiLabelValue;
      };
    };
    readonly blockList: {
      readonly steps: UiLabelValue;
      readonly addStep: UiLabelValue;
      readonly empty: UiLabelValue;
      readonly emptyStep: UiLabelValue;
      readonly required: UiLabelValue;
      readonly renameTarget: UiLabelValue;
      readonly moreTarget: UiLabelValue;
      readonly rename: UiLabelValue;
      readonly duplicate: UiLabelValue;
      readonly copy: UiLabelValue;
      readonly cut: UiLabelValue;
      readonly paste: UiLabelValue;
      readonly moveUp: UiLabelValue;
      readonly moveDown: UiLabelValue;
      readonly movePreviousStep: UiLabelValue;
      readonly moveNextStep: UiLabelValue;
      readonly keyboardHelp: UiLabelValue;
      readonly selected: UiLabelValue;
      readonly moved: UiLabelValue;
      readonly movedMany: UiLabelValue;
      readonly removed: UiLabelValue;
      readonly duplicated: UiLabelValue;
      readonly copied: UiLabelValue;
      readonly cutDone: UiLabelValue;
      readonly pasted: UiLabelValue;
      readonly renamed: UiLabelValue;
      readonly renameCancelled: UiLabelValue;
      readonly dragCancelled: UiLabelValue;
    };
    readonly tableStepper: {
      readonly decrement: UiLabelValue;
      readonly increment: UiLabelValue;
      readonly value: UiLabelValue;
    };
    readonly ring: {
      readonly demo: UiLabelValue;
    };
    readonly iconSelector: {
      readonly mode: {
        readonly url: UiLabelValue;
        readonly shortcode: UiLabelValue;
        readonly math: UiLabelValue;
        readonly data: UiLabelValue;
        readonly emoji: UiLabelValue;
        readonly text: UiLabelValue;
        readonly vector: UiLabelValue;
      };
    };
    readonly stepper: {
      readonly demo: UiLabelValue;
    };
    readonly engagement: {
      readonly actions: UiLabelValue;
      readonly viewport: UiLabelValue;
    };
    readonly windowSearch: {
      readonly title: UiLabelValue;
      readonly action: UiLabelValue;
      readonly actionActive: UiLabelValue;
      readonly suggestions: UiLabelValue;
      readonly noMatches: UiLabelValue;
    };
    readonly flowSpotlight: {
      readonly typeToAdd: UiLabelValue;
      readonly collapseSuggestions: UiLabelValue;
      readonly showAllSuggestions: UiLabelValue;
    };
    readonly nodeGraph: {
      readonly connectPorts: UiLabelValue;
      readonly sourceNode: UiLabelValue;
      readonly sourcePort: UiLabelValue;
      readonly targetNode: UiLabelValue;
      readonly targetPort: UiLabelValue;
      readonly choosePort: UiLabelValue;
      readonly previousEntries: UiLabelValue;
      readonly nextEntries: UiLabelValue;
      readonly entriesOf: UiLabelValue;
      readonly allConnections: UiLabelValue;
      readonly connect: UiLabelValue;
      readonly cancelConnection: UiLabelValue;
      readonly connections: UiLabelValue;
      readonly disconnect: UiLabelValue;
      readonly connected: UiLabelValue;
      readonly disconnected: UiLabelValue;
      readonly connectionCancelled: UiLabelValue;
      readonly fitGraph: UiLabelValue;
      readonly incompatiblePorts: UiLabelValue;
      readonly keyboardHelp: UiLabelValue;
      readonly exactValue: UiLabelValue;
      readonly noteText: UiLabelValue;
      readonly clusterName: UiLabelValue;
      readonly tidySelection: UiLabelValue;
      readonly editInput: UiLabelValue;
      readonly resetInput: UiLabelValue;
      readonly applyInput: UiLabelValue;
      readonly inputTooLarge: UiLabelValue;
      readonly clusterPath: UiLabelValue;
      readonly clusterRoot: UiLabelValue;
      readonly clusterReadOnly: UiLabelValue;
      readonly clusterAddInput: UiLabelValue;
      readonly clusterAddOutput: UiLabelValue;
      readonly clusterPorts: UiLabelValue;
      readonly clusterInputs: UiLabelValue;
      readonly clusterOutputs: UiLabelValue;
      readonly clusterPortName: UiLabelValue;
      readonly clusterPortList: UiLabelValue;
      readonly clusterPortUp: UiLabelValue;
      readonly clusterPortDown: UiLabelValue;
      readonly clusterPortRemove: UiLabelValue;
      readonly clusterItem: UiLabelValue;
      readonly clusterPreviousItem: UiLabelValue;
      readonly clusterNextItem: UiLabelValue;
      readonly clusterRound: UiLabelValue;
      readonly clusterPreviousRound: UiLabelValue;
      readonly clusterNextRound: UiLabelValue;
      readonly clusterValuesLoading: UiLabelValue;
      readonly clusterValuesCancel: UiLabelValue;
      readonly duplicate: UiLabelValue;
      readonly group: UiLabelValue;
      readonly ungroup: UiLabelValue;
      readonly renameCluster: UiLabelValue;
      readonly openCluster: UiLabelValue;
      readonly openDefinition: UiLabelValue;
      readonly disable: UiLabelValue;
      readonly enable: UiLabelValue;
      readonly nodes: UiLabelValue;
      readonly wires: UiLabelValue;
      readonly problems: UiLabelValue;
      readonly input: UiLabelValue;
      readonly output: UiLabelValue;
      readonly unconnected: UiLabelValue;
      readonly value: UiLabelValue;
      readonly result: UiLabelValue;
      readonly items: UiLabelValue;
      readonly more: UiLabelValue;
      readonly evaluationProgress: UiLabelValue;
      readonly evaluationOf: UiLabelValue;
      readonly cancelEvaluation: UiLabelValue;
      readonly evaluateAgain: UiLabelValue;
      readonly provisional: UiLabelValue;
      readonly kind: {
        readonly node: UiLabelValue;
        readonly neuron: UiLabelValue;
        readonly inputSlider: UiLabelValue;
        readonly inputNote: UiLabelValue;
        readonly inputImage: UiLabelValue;
        readonly variable: UiLabelValue;
        readonly outputPreview: UiLabelValue;
        readonly outputAction: UiLabelValue;
        readonly outputExport: UiLabelValue;
        readonly cluster: UiLabelValue;
      };
      readonly state: {
        readonly ok: UiLabelValue;
        readonly queued: UiLabelValue;
        readonly computing: UiLabelValue;
        readonly error: UiLabelValue;
        readonly blocked: UiLabelValue;
        readonly skipped: UiLabelValue;
        readonly disabled: UiLabelValue;
      };
      readonly align: {
        readonly left: UiLabelValue;
        readonly centerH: UiLabelValue;
        readonly right: UiLabelValue;
        readonly top: UiLabelValue;
        readonly centerV: UiLabelValue;
        readonly bottom: UiLabelValue;
      };
      readonly portType: {
        readonly geometry: UiLabelValue;
        readonly vector: UiLabelValue;
        readonly point: UiLabelValue;
        readonly number: UiLabelValue;
        readonly text: UiLabelValue;
        readonly boolean: UiLabelValue;
        readonly list: UiLabelValue;
      };
    };
    readonly sync: {
      readonly attach: UiLabelValue;
      readonly detach: UiLabelValue;
      readonly browse: UiLabelValue;
      readonly statusLabel: UiLabelValue;
      readonly live: UiLabelValue;
      readonly payloadUploading: UiLabelValue;
      readonly payloadFetching: UiLabelValue;
      readonly payloadUploadStopped: UiLabelValue;
      readonly payloadFetchStopped: UiLabelValue;
      readonly payloadCancel: UiLabelValue;
      readonly payloadRetry: UiLabelValue;
      readonly connecting: UiLabelValue;
      readonly reconnecting: UiLabelValue;
      readonly offline: UiLabelValue;
      readonly signedOut: UiLabelValue;
      readonly peerOne: UiLabelValue;
      readonly peerMany: UiLabelValue;
      readonly saved: UiLabelValue;
      readonly unsaved: UiLabelValue;
      readonly pending: UiLabelValue;
      /** 🫧️ The images of waiting edits are uploading, or their upload is stopped. */
      readonly uploadingImages: UiLabelValue;
      readonly uploadStopped: UiLabelValue;
      readonly uploadCancel: UiLabelValue;
      readonly uploadResume: UiLabelValue;
      readonly hubLabel: UiLabelValue;
      readonly hubSignIn: UiLabelValue;
      readonly online: UiLabelValue;
      readonly localOnly: UiLabelValue;
      readonly backboneFile: UiLabelValue;
      readonly backboneFolder: UiLabelValue;
      readonly backboneRemote: UiLabelValue;
      /** 📎️ Attaching the document to a folder, a file or a hub failed; nothing is saved there. */
      readonly attachFailed: UiLabelValue;
      /** 🪪️ The focused program has no document of its own, so there is nothing to attach to a folder, a file or a hub. */
      readonly documentUnidentified: UiLabelValue;
      /** 💻️ The offer to reconnect the folder this device remembers for the booted document (`os.config.local-folders`). */
      readonly reconnect: {
        readonly label: UiLabelValue;
        /** 📁️ Names the folder: `{{folder}}`. */
        readonly message: UiLabelValue;
        readonly attach: UiLabelValue;
        readonly forget: UiLabelValue;
      };
    };
    readonly ink: {
      readonly link: UiLabelValue;
      readonly bold: UiLabelValue;
      readonly italic: UiLabelValue;
      readonly underline: UiLabelValue;
      readonly editText: UiLabelValue;
      readonly editCell: UiLabelValue;
      readonly insertLink: UiLabelValue;
      readonly linkUrlPrompt: UiLabelValue;
    };
    readonly surfaceContextMenu: {
      readonly architecture: UiLabelValue;
      readonly attraction: UiLabelValue;
      readonly block: UiLabelValue;
      readonly edge: UiLabelValue;
      readonly entry: UiLabelValue;
      readonly feature: UiLabelValue;
      readonly group: UiLabelValue;
      readonly handle: UiLabelValue;
      readonly layer: UiLabelValue;
      readonly object: UiLabelValue;
      readonly part: UiLabelValue;
      readonly path: UiLabelValue;
      readonly pixel: UiLabelValue;
      readonly position: UiLabelValue;
      readonly reference: UiLabelValue;
      readonly route: UiLabelValue;
      readonly slider: UiLabelValue;
      readonly vortex: UiLabelValue;
      readonly file: UiLabelValue;
      readonly workspace: UiLabelValue;
      readonly canvas: UiLabelValue;
      readonly scene: UiLabelValue;
      readonly placementSuggestions: UiLabelValue;
      readonly node: UiLabelValue;
      readonly flow: UiLabelValue;
      readonly row: UiLabelValue;
      readonly paint: UiLabelValue;
      readonly board: UiLabelValue;
      readonly ink: UiLabelValue;
      readonly history: UiLabelValue;
      readonly step: UiLabelValue;
      readonly diff: UiLabelValue;
      readonly event: UiLabelValue;
      readonly editor: UiLabelValue;
      readonly map: UiLabelValue;
    };
    /** ⚖️ Mutation-outcome vocabulary (contract freeze `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-
     * AND-FIRST-CLASS-CONFLICTS` §C2/§C3/§C9) — `level.*` mirrors `Severity`, `code.*` the frozen
     * nine `mutation.*` codes (UI localizes by code, never by parsing the English `message` prose),
     * `policy.*` the three `MergePolicy` choices plus the settings row's own label, `rejected.*` the
     * `ShellHost` toast for a rejected local dispatch. */
    readonly mutation: {
      readonly level: {
        readonly info: UiLabelValue;
        readonly warning: UiLabelValue;
        readonly error: UiLabelValue;
        readonly fatal: UiLabelValue;
      };
      readonly code: {
        readonly targetMissing: UiLabelValue;
        readonly targetReferenced: UiLabelValue;
        readonly targetMismatch: UiLabelValue;
        readonly noOp: UiLabelValue;
        readonly partial: UiLabelValue;
        readonly clamped: UiLabelValue;
        readonly preconditionDrifted: UiLabelValue;
        readonly duplicateId: UiLabelValue;
        readonly invariant: UiLabelValue;
        readonly inverseRefused: UiLabelValue;
        readonly cascade: UiLabelValue;
        readonly apply: UiLabelValue;
      };
      /** 📜️ `history.*` refusals of the event log: `foreignTransition` = an undo or redo naming another author's edit. */
      readonly history: {
        readonly foreignTransition: UiLabelValue;
      };
      readonly policy: {
        readonly laissezFaire: { readonly label: UiLabelValue; readonly description: UiLabelValue };
        readonly normal: { readonly label: UiLabelValue; readonly description: UiLabelValue };
        readonly vigilant: { readonly label: UiLabelValue; readonly description: UiLabelValue };
        readonly setting: { readonly label: UiLabelValue };
      };
      readonly rejected: {
        readonly title: UiLabelValue;
        readonly body: UiLabelValue;
      };
    };
    /** ⚔️ First-class conflict vocabulary (contract freeze §C5/§C9) — the `📌️ChromePanels` Conflicts
     * panel's own chrome strings; per-conflict `MutationMessage`s reuse `ui.mutation.*` above. */
    readonly conflict: {
      readonly panel: UiLabelValue;
      readonly none: UiLabelValue;
      readonly accept: UiLabelValue;
      readonly discard: UiLabelValue;
      readonly quarantined: UiLabelValue;
      readonly degraded: UiLabelValue;
      /** 🧱️ A change could not be reapplied after the history below it changed. */
      readonly replayFailed: UiLabelValue;
      /** 🌐️ The hub refused one of this human's command batches; the edit was rolled back locally. */
      readonly hubRejected: UiLabelValue;
      /** 🌎️ The hub applied one of this human's command batches in a transformed form (a concurrent edit won). */
      readonly hubTransformed: UiLabelValue;
      /** ✏️ Why the hub refused a batch: another human changed the same part concurrently (a touched-region conflict). */
      readonly hubConcurrentEdit: UiLabelValue;
      /** 🛑️ Why the hub refused a batch: it breaks a structural rule a concurrent change by another human now holds. */
      readonly hubConcurrentInvariant: UiLabelValue;
      /** 🚫️ A batch this device refused before sending it (`CommandRejectionV1`'s `local.*` codes), one line per reason. */
      readonly local: {
        /** 🔒️ `local.read-only`: the verified execution target admits no edit. */
        readonly readOnly: UiLabelValue;
        /** 📦️ `local.queue-full` and `local.backbone-capacity`: too many changes are still waiting to be saved. */
        readonly queueFull: UiLabelValue;
        /** 🪞️ `local.backbone-duplicate`: the change is already waiting to be saved. */
        readonly duplicate: UiLabelValue;
        /** ⏳️ `local.backbone-pair-unavailable`: the document has no verified state to admit changes against yet. */
        readonly notReady: UiLabelValue;
        /** 📄️ `local.backbone-scope-mismatch`: the change names another document. */
        readonly foreignDocument: UiLabelValue;
        /** 🧩️ `local.backbone-malformed`: the change does not decode. */
        readonly unreadable: UiLabelValue;
        /** 📏️ `local.socket-frame-ceiling`: one change alone exceeds what the connection carries. */
        readonly tooLarge: UiLabelValue;
      };
    };
    /** 👥️ `PresenceBar` roster chrome (ticket `26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-STUDIOS`
     * lane 2-F) — the `(space, document, surface)` peer list's own aria strings; per-peer display names are
     * runtime data, never a translation key. */
    readonly presence: {
      readonly selected: UiLabelValue;
      readonly roster: UiLabelValue;
      readonly empty: UiLabelValue;
      readonly overflow: UiLabelValue;
      readonly role: {
        readonly author: UiLabelValue;
        readonly spectator: UiLabelValue;
      };
      readonly kind: {
        readonly agent: UiLabelValue;
      };
    };
    /** ⏪️ History-editing chrome of non-destructive history editing (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING):
     * the persistent band, the per-window indicator, the remappable `ui.timeTravel.accept|discard|exit` chords and
     * the localized `timeTravel.*` refusals. Every text is a row of the one `labels` table of the shared band corpus
     * (`🧫️time-travel-band`), which the wgpu shell embeds; stage and refusal texts are the `⏪️time-travel` module's own
     * `TIME_TRAVEL_LABELS`. */
    readonly timeTravel: {
      readonly band: UiLabelValue;
      readonly indicator: UiLabelValue;
      readonly indicatorTarget: UiLabelValue;
      readonly stage: {
        readonly editing: UiLabelValue;
        readonly replaying: UiLabelValue;
        readonly reviewing: UiLabelValue;
        readonly choosing: UiLabelValue;
        readonly finalizing: UiLabelValue;
      };
      readonly target: UiLabelValue;
      readonly progress: UiLabelValue;
      readonly preparationProgress: UiLabelValue;
      readonly processed: UiLabelValue;
      readonly worst: UiLabelValue;
      readonly review: {
        readonly noChanges: UiLabelValue;
        readonly needsReplay: UiLabelValue;
        readonly blocked: UiLabelValue;
        readonly ready: UiLabelValue;
      };
      readonly accepted: UiLabelValue;
      readonly accept: UiLabelValue;
      readonly discard: UiLabelValue;
      readonly exit: UiLabelValue;
      readonly finalize: UiLabelValue;
      readonly back: UiLabelValue;
      readonly cancelReplay: UiLabelValue;
      readonly rerun: UiLabelValue;
      readonly nextProblem: UiLabelValue;
      /** 🔓️ A peer's open history edit, labelled from this replica's own history rows (no locale text on the wire). */
      readonly peer: {
        readonly editingRow: UiLabelValue;
        readonly editingTarget: UiLabelValue;
        readonly editingHistory: UiLabelValue;
      };
      readonly refusal: {
        readonly frozen: UiLabelValue;
        readonly unchanged: UiLabelValue;
        readonly illegal: UiLabelValue;
        readonly stale: UiLabelValue;
        readonly blocked: UiLabelValue;
        readonly empty: UiLabelValue;
        readonly cancelled: UiLabelValue;
        readonly nameInvalid: UiLabelValue;
        readonly busy: UiLabelValue;
        readonly unknownMutation: UiLabelValue;
        readonly notEditable: UiLabelValue;
        readonly unknownInput: UiLabelValue;
        readonly invalidInput: UiLabelValue;
        readonly noSelection: UiLabelValue;
        readonly nameRequired: UiLabelValue;
        readonly schemaUnavailable: UiLabelValue;
        readonly replayFaulted: UiLabelValue;
        readonly commitFailed: UiLabelValue;
        readonly memberGone: UiLabelValue;
        readonly notWithdrawable: UiLabelValue;
        readonly editorClosed: UiLabelValue;
        readonly readOnly: UiLabelValue;
      };
    };
    /** 🛟️ The hub and event-log refusals of history transitions (`history.malformed-transition`,
     * `history.unknown-target`, `history.transition-refused`), byte-equal with the wgpu shell. */
    readonly history: {
      readonly refusal: {
        readonly malformedTransition: UiLabelValue;
        readonly unknownTarget: UiLabelValue;
        readonly transitionRefused: UiLabelValue;
      };
    };
    /** 🧷️ A staged reference input (W1-E `reference_list` recipe semantics): chips, their remove control, the empty
     * line and the "use current selection" button. */
    readonly referenceList: {
      readonly useSelection: UiLabelValue;
      readonly remove: UiLabelValue;
      readonly empty: UiLabelValue;
      readonly search: UiLabelValue;
      readonly choose: UiLabelValue;
      readonly loading: UiLabelValue;
      readonly unavailable: UiLabelValue;
      readonly unnamed: UiLabelValue;
    };
    /** 🎨️ A staged colour input (W1-E `color_input` recipe semantics): the hex field and the alpha slider beside the swatch. */
    readonly colorInput: {
      readonly hex: UiLabelValue;
      readonly alpha: UiLabelValue;
    };
    /** 🫥️ A staged input whose value admits `null` (`ActionArgDef.nullable`): the toggle that clears it. */
    readonly nullableInput: {
      readonly clear: UiLabelValue;
    };
    /** 🛑️ A staged input still unresolved: the field's own message and the disabled Execute's reason naming the fields. */
    readonly requiredInput: {
      readonly missing: UiLabelValue;
      readonly invalidChoice: UiLabelValue;
      readonly blocked: UiLabelValue;
    };
  };
  readonly settings: {
    readonly layout: {
      readonly desktop: UiLabelValue;
      readonly tablet: UiLabelValue;
      readonly mobile: UiLabelValue;
    };
    readonly driver: {
      readonly select: UiLabelValue;
      readonly default: UiLabelValue;
      readonly compact: UiLabelValue;
      readonly labels: UiLabelValue;
      readonly labelsOption: {
        readonly full: UiLabelValue;
        readonly icons: UiLabelValue;
      };
      readonly labelTier: UiLabelValue;
      readonly labelTierOption: {
        readonly beginner: UiLabelValue;
        readonly normal: UiLabelValue;
      };
      readonly drag: UiLabelValue;
      readonly dragOption: {
        readonly handle: UiLabelValue;
        readonly surface: UiLabelValue;
      };
      readonly chrome: UiLabelValue;
      readonly chromeOption: {
        readonly always: UiLabelValue;
        readonly hover: UiLabelValue;
      };
      readonly gumball: UiLabelValue;
      readonly gumballOption: {
        readonly always: UiLabelValue;
        readonly hover: UiLabelValue;
      };
      readonly tooltips: UiLabelValue;
      readonly tooltipsOption: {
        readonly full: UiLabelValue;
        readonly minimal: UiLabelValue;
        readonly none: UiLabelValue;
      };
      readonly hotkeys: UiLabelValue;
      readonly hotkeysOption: {
        readonly inline: UiLabelValue;
        readonly tooltip: UiLabelValue;
        readonly none: UiLabelValue;
      };
      readonly save: UiLabelValue;
      readonly savePlaceholder: UiLabelValue;
      readonly delete: UiLabelValue;
      readonly dirty: UiLabelValue;
    };
    readonly keybindings: {
      readonly capture: UiLabelValue;
      readonly reset: UiLabelValue;
      readonly conflict: UiLabelValue;
      readonly pressKeys: UiLabelValue;
    };
  };
  readonly tooltip: {
    readonly manual: UiLabelValue;
    readonly tutorial: UiLabelValue;
  };
  readonly introduction: {
    readonly skip: UiLabelValue;
    readonly back: UiLabelValue;
    readonly next: UiLabelValue;
    readonly done: UiLabelValue;
  };
  readonly tutorial: {
    readonly play: UiLabelValue;
    readonly pause: UiLabelValue;
    readonly stop: UiLabelValue;
    readonly rate: UiLabelValue;
    readonly mute: UiLabelValue;
    readonly captions: UiLabelValue;
    readonly record: UiLabelValue;
    readonly recording: UiLabelValue;
    readonly addChapter: UiLabelValue;
    readonly chapter: UiLabelValue;
  };
};

/** 🔑️ Dot-path union of keys in {@link UiTranslationSchema}. */
export type UiTranslationKey = DeepUiTranslationKeys<UiTranslationSchema>;

/** 📔️ Compile-time check that ribbon collection ids have chrome translation keys. */
export type AssertUiRibbonParentKeysCovered<Categories extends string> = {
  readonly [K in Categories]: `ui.ribbon.parent.${K}` extends UiTranslationKey ? true : false;
}[Categories] extends true
  ? true
  : false;

/** 📖️ Compile-time check that every {@link UiLocale} has a settings-dropdown label key. */
export type AssertUiSettingsLanguageKeysCovered<Locales extends string> = {
  readonly [L in Locales]: `ui.settings.language.${L}` extends UiTranslationKey ? true : false;
}[Locales] extends true
  ? true
  : false;

/** 🗣️ Chrome-known terminology ids — single source `@semio-tech/framework`'s `ShellTerminology`; app-declared ids beyond this set fall back to their raw id in the dropdown. */
export type UiChromeTerminologyId = ShellTerminology;

/** 📕️ Compile-time check that every {@link UiChromeTerminologyId} has a settings-dropdown label key. */
export type AssertUiSettingsTerminologyKeysCovered<Ids extends string> = {
  readonly [I in Ids]: `ui.settings.terminology.${I}` extends UiTranslationKey ? true : false;
}[Ids] extends true
  ? true
  : false;

/** 🔤️ Typed translate function for domain-neutral chrome keys. */
export type UiTranslateFn = <K extends UiTranslationKey>(key: K, options?: Record<string, unknown>) => unknown;

/** ⚙️ Shared UI i18n port (runs on the owned translation engine of `🌐️i18n/🔡️instance`; no translation library is imported outside it). */
export interface UiI18nPort {
  readonly t: UiTranslateFn;
  /** 🗺️ A key resolved in one given locale, whatever locale the port stands at — for text journalled in every locale. */
  tIn<K extends UiTranslationKey>(locale: UiLocale, key: K, options?: Record<string, unknown>): unknown;
  /** 🔍️ Whether the live bundles define `key` — for a caller holding an open id space that only sometimes names a label. */
  exists(key: string): boolean;
  changeLanguage(locale: UiLocale): Promise<unknown>;
  readonly language: string | undefined;
  readonly resolvedLanguage: string | undefined;
  readonly isInitialized: boolean;
}

declare const uiRegisteredTranslationKeyBrand: unique symbol;
/** 🔖️ Key branded by {@link registerUiTranslationBundles} — only obtainable from the caster it
 * returns, so a value of this type provably exists in every {@link UiLocale} bundle registered together
 * with it. Products (coda, compose, …) hold this instead of hand-rolling their own translation-key union
 * and casting into `useLabel`. */
export type UiRegisteredTranslationKey = string & { readonly [uiRegisteredTranslationKeyBrand]: true };
// #endregion I18n
