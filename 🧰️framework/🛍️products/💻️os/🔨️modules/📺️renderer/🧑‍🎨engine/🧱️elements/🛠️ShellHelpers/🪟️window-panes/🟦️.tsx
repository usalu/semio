/** 🪟️ Window panes: the action categories, the category tree and the window action pane. The window measures, utility bar options, staged argument controls, keyboard chords and clipboard activation live in the child folders.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHelpers}.
 */
// #region 🔌️Adapters
import { ellipsisLabelV1 } from "../➕️ellipsis-label/🟦️.ts";
import { presentValueRequestV1 } from "../../🏛️ShellHost/📸️present-values/🟦️.ts";
import { PresentValuesNoticeV1, PresentValuesProbeV1, presentValuesTextV1 } from "../../🏛️ShellHost/📸️present-values/🪧️notice/🟦️.tsx";
import { type ActionDefinition, type ActionDescriptor, type AppDefinition, type AppWindowKindDefinition, type ArtifactKindChoice, effectiveActionArgs, type PluginAppLabelsOverlay, resolveWindowPaneActionsV1, SHELL_LOCALES, unresolvedActionArgs, type WindowEngagement, type WindowMeasure } from "@semio-tech/framework";
import { childElementId, formatKeybindingShortcut, Icon, type IconName, Tree, type TreeDataItem, type TreeDataSection, UI_TERMINOLOGY_NATIVE } from "@semio-tech/ui-react";
// #endregion 🔌️Adapters
import { type ReactElement, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { type ActionPaneState, actionStageKey } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { type ShellAction } from "../../🐚️Shell/🎛️shell-actions/🟦️.ts";
import { inputActionWithWindowV1, type ShellInputActionV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { actionDescriptionText, EMPTY_APP_LABELS_OVERLAY, resolveActionArgDef, resolveAppLabel, type ResolvedActionDefinition, resolveManifestLabel, ribbonParentLabel, shellLabel } from "../🏷️labels/🟦️.tsx";
import { FRAMEWORK_RESERVED_ACTION_IDS } from "../🔩️plumbing/🆔️action-ids/🟦️.ts";
import { actionRequiresStagedForm, stagedArgIssueRows, stagedArgTreeItem } from "./📝️staged-args/🟦️.tsx";

//#region ShellHelpers
//#region 🧰️WindowActionPane
/** 🗂️ Category id for one action: declared category, else `"history"` for history actions, else `"actions"` (mirrors the command-palette fallback at {@link resolveCommands}'s sibling `searchItems` builder). */
export function actionCategoryId(action: Pick<ActionDefinition, "category" | "kind">): string {
  return action.category ?? (action.kind === "history" ? "history" : "actions");
}

/** 🗂️ Resolves an action category's display label: the app's own group-label overlay first, then the shared `ui.ribbon.parent.*` chrome vocabulary for known category ids ({@link ribbonParentLabel}), else the raw id (mirrors {@link resolveUtilityGroupLabel}). */
function actionCategoryLabel(category: string, appLabelsOverlay: PluginAppLabelsOverlay): string {
  return resolveAppLabel(appLabelsOverlay, "group", category, ribbonParentLabel(category) ?? category);
}

/** 🗂️ Ordered, deduped categories from resolved actions (sibling of {@link commandCategories}). */
export function actionCategories(actions: readonly ActionDefinition[], appLabelsOverlay: PluginAppLabelsOverlay = EMPTY_APP_LABELS_OVERLAY): { readonly id: string; readonly label: string }[] {
  const seen = new Set<string>();
  const categories: { readonly id: string; readonly label: string }[] = [];
  for (const action of actions) {
    const id = actionCategoryId(action);
    if (seen.has(id)) continue;
    seen.add(id);
    categories.push({ id, label: actionCategoryLabel(id, appLabelsOverlay) });
  }
  return categories;
}

/** 📝️ The Actions rail row label: the text itself, or — when the action declares a description — the text carrying it as tooltip (`title`) and accessible description (`aria-description`). */
export function actionRowLabel(text: string, description: string | undefined): ReactNode {
  return description === undefined ? text : <span title={description} aria-description={description}>{text}</span>;
}

/**
 * 🎛️ Category sections of one window's Actions rail (Tree twin of {@link buildCommandCategoryTree}):
 * one section per category, zero-arg actions fire directly, arg-carrying actions toggle a sibling form
 * section — exactly {@link buildCommandCategoryTree}'s list/form split, localized per category so
 * multiple categories can render side by side. Only one action (across all categories) is expanded at a
 * time, per `expandedActionId`.
 */
export function buildActionCategoryTree(
  windowId: string,
  controllerId: string,
  actions: readonly ResolvedActionDefinition[],
  expandedActionId: string | null,
  stagedArgsByKey: Readonly<Record<string, Readonly<Record<string, unknown>>>>,
  disabled: boolean,
  onExpandedChange: (actionId: string | null) => void,
  onStageArg: (actionId: string, argId: string, value: unknown) => void,
  onResetArgs: (actionId: string) => void,
  onExecute: (descriptor: ActionDescriptor) => void,
  appLabelsOverlay: PluginAppLabelsOverlay = EMPTY_APP_LABELS_OVERLAY,
): TreeDataSection[] {
  const categories = actionCategories(actions, appLabelsOverlay);
  const expandedAction = expandedActionId ? actions.find((action) => action.id === expandedActionId) : undefined;
  const sections: TreeDataSection[] = [];
  for (const category of categories) {
    const categoryActions = actions.filter((action) => actionCategoryId(action) === category.id);
    sections.push({
      id: `action.category.${category.id}`,
      label: category.label,
      defaultOpen: true,
      items: categoryActions.map((action): TreeDataItem => {
        const icon = action.iconId ? <Icon icon={action.iconId as IconName} size="small" /> : undefined;
        const rowDisabled = utilityBlocksAction(disabled, action.id);
        const rowClassName = rowDisabled ? "opacity-50" : undefined;
        const label = actionRowLabel(action.label, action.description);
        if (!actionRequiresStagedForm(action)) {
          return { id: `action.${action.id}`, label, icon, className: rowClassName, disabled: rowDisabled, onClick: () => !rowDisabled && onExecute({ controllerId, action: action.id }) };
        }
        const expanded = expandedActionId === action.id;
        return {
          id: `action.${action.id}`,
          label: actionRowLabel(ellipsisLabelV1(action.label), action.description),
          icon: icon ?? <Icon icon={expanded ? "chevron-down" : "chevron-right"} size="small" />,
          className: rowClassName, disabled: rowDisabled,
          onClick: () => !rowDisabled && onExpandedChange(expanded ? null : action.id),
        };
      }),
    });
    if (expandedAction && actionCategoryId(expandedAction) === category.id) {
      const staged = stagedArgsByKey[actionStageKey(windowId, expandedAction.id)] ?? {};
      const effective = effectiveActionArgs(expandedAction.args, staged);
      const missing = unresolvedActionArgs(expandedAction.args, effective);
      const formDisabled = utilityBlocksAction(disabled, expandedAction.id);
      const request = presentValueRequestV1(staged);
      const waiting = request?.state;
      const executeDisabled = formDisabled || waiting !== undefined || missing.length > 0;
      const formKey = actionStageKey(windowId, expandedAction.id);
      sections.push({
        id: `action.category.${category.id}.form`,
        label: expandedAction.label,
        defaultOpen: true,
        items: [...(request === undefined ? [] : [{ id: `action.${expandedAction.id}.presentValues`, label: "", control: <PresentValuesNoticeV1 request={request} /> }]), ...stagedArgIssueRows(`action.${expandedAction.id}.form.issues`, expandedAction.args, waiting === undefined ? missing : []), ...expandedAction.args.filter((def) => def.presentation?.kind !== "hidden").map((def, position) => {
          const item = stagedArgTreeItem(
            `action.${expandedAction.id}.arg.${def.id}`,
            def, effective[def.id], (value) => onStageArg(expandedAction.id, def.id, value), formDisabled,
            childElementId("framework.window", windowId, "action", expandedAction.id, "arg", def.id),
          );
          return position === 0 ? { ...item, control: <div className="contents">{item.control}<PresentValuesProbeV1 kind="pane" windowId={windowId} formKey={formKey} action={expandedAction.id} /></div> } : item;
        })],
        actions: [
          {
            id: childElementId("framework.window", windowId, "action", expandedAction.id, "execute"),
            icon: <Icon icon="check" size="small" />,
            text: shellLabel("ui.common.execute"),
            disabled: executeDisabled,
            busy: waiting === "pending",
            reason: (waiting !== undefined ? presentValuesTextV1(waiting) : missing.map((id) => expandedAction.args.find((def) => def.id === id)!.label).join(", ")) || undefined,
            onClick: () => { if (!executeDisabled) onExecute({ controllerId, action: expandedAction.id, args: effective }); },
          },
          {
            id: childElementId("framework.window", windowId, "action", expandedAction.id, "reset"),
            icon: <Icon icon="undo" size="small" />,
            text: shellLabel("ui.common.reset"),
            disabled: formDisabled,
            onClick: () => onResetArgs(expandedAction.id),
          },
        ],
      });
    }
  }
  return sections;
}

/** 🎛️ Props for the per-window Action rail body (P1/P2). */
export type WindowActionPaneProps = {
  readonly windowId: string;
  readonly controllerId: string;
  readonly actions: readonly ResolvedActionDefinition[];
  readonly expandedActionId: string | null;
  readonly stagedArgsByKey: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  readonly disabled: boolean;
  readonly onExpandedChange: (actionId: string | null) => void;
  readonly onStageArg: (actionId: string, argId: string, value: unknown) => void;
  readonly onResetArgs: (actionId: string) => void;
  readonly onExecute: (descriptor: ActionDescriptor) => void;
  readonly appLabelsOverlay?: PluginAppLabelsOverlay;
};

function utilityBlocksAction(disabled: boolean, action: string): boolean {
  return disabled && !FRAMEWORK_RESERVED_ACTION_IDS.has(action);
}

function WindowActionTree({ sections }: { readonly sections: TreeDataSection[] }): ReactElement {
  return (
    <div data-slot="window-action-pane" className="flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto overscroll-contain">
      <Tree className="shrink-0" sections={sections} showLines={false} sortableSections={false} />
    </div>
  );
}

/**
 * 🎛️ The per-window Actions rail body (P1/P2), grouped into categories like the command panel. Zero-arg
 * actions fire directly; arg-carrying actions expand a locally-buffered staged form (same inline
 * property-row controls as utility measures) — nothing dispatches on edit, effective value is
 * `staged ?? default ?? unset` — and the dispatch is stamped with the rail's OWN window id (`inputActionWithWindowV1`), never the focused window's — Execute is enabled only when every required arg has an effective value,
 * fires exactly ONE `ActionDescriptor` with the merged args, and keeps the staged values afterward.
 * When `disabled` (an active utility with `allowsActionsWhileActive === false`), only framework-reserved actions remain available.
 */
export function WindowActionPane(props: WindowActionPaneProps): ReactElement {
  const { windowId, controllerId, actions, expandedActionId, stagedArgsByKey, disabled, onExpandedChange, onStageArg, onResetArgs, onExecute, appLabelsOverlay } = props;
  const sections = buildActionCategoryTree(windowId, controllerId, actions, expandedActionId, stagedArgsByKey, disabled, onExpandedChange, onStageArg, onResetArgs, onExecute, appLabelsOverlay);
  return <WindowActionTree sections={sections} />;
}

/** 🗂️ The window measure group that is a window's catalogue (Rust `CATALOGUE_MEASURE_ID`). */
export const CATALOGUE_MEASURE_ID = "catalogue";

type CatalogueRow = Extract<WindowMeasure, { kind: "toggle" }>;
type CatalogueGroup = Extract<WindowMeasure, { kind: "group" }>;
type CatalogueState = Extract<NonNullable<WindowEngagement["controls"]>[number], { kind: "catalogueState" }>;

/** 🗂️ The categories an app published for this window's Actions panel, `undefined` while it published none. They arrive with
 * the window's measures, once per change. */
export function windowCatalogueGroups(measures: readonly WindowMeasure[] | undefined): readonly CatalogueGroup[] | undefined {
  const catalogue = measures?.find((measure) => measure.kind === "group" && measure.id === CATALOGUE_MEASURE_ID) as CatalogueGroup | undefined;
  const groups = catalogue?.children.filter((child): child is CatalogueGroup => child.kind === "group");
  return groups?.length ? groups : undefined;
}

/** 🗂️ The tree of one published catalogue: a section per category, a row per entry with its icon, chord and, when it cannot be
 * used now, its reason; the running tool is marked. The tree's own search field covers every row. */
export function buildWindowCatalogueTree(groups: readonly CatalogueGroup[], state: CatalogueState | undefined, onExecute: (descriptor: ActionDescriptor) => void, gated = false): TreeDataSection[] {
  const unusable = new Set(state?.disabled ?? []);
  return groups.map((group) => ({
    id: group.id,
    label: group.label,
    defaultOpen: true,
    items: group.children
      .filter((child): child is CatalogueRow => child.kind === "toggle")
      .map((row): TreeDataItem => {
        const disabled = unusable.has(row.id) || utilityBlocksAction(gated, row.onChange.action);
        const reason = unusable.has(row.id) ? (state?.reason ?? undefined) : undefined;
        const pressed = row.pressed === true || row.id === `${CATALOGUE_MEASURE_ID}.${state?.running}`;
        const chord = row.text ? formatKeybindingShortcut(row.text) : undefined;
        return {
          id: row.id,
          keywords: row.id.slice(CATALOGUE_MEASURE_ID.length + 1),
          label: (
            <span title={reason ?? row.label} aria-description={reason} aria-keyshortcuts={chord} aria-current={pressed ? "true" : undefined} className="flex min-w-0 flex-1 items-center justify-between gap-2">
              <span className={pressed ? "truncate font-semibold" : "truncate"}>{row.label}</span>
              {chord === undefined ? null : <kbd className="shrink-0 text-muted-foreground">{chord}</kbd>}
            </span>
          ),
          icon: row.iconId ? <Icon icon={row.iconId as IconName} size="small" /> : undefined,
          className: disabled ? "opacity-50" : pressed ? "bg-accent" : undefined,
          disabled,
          onClick: () => !disabled && onExecute(row.onChange),
        };
      }),
  }));
}

/** 🗂️ The Actions rail body of an app that publishes a catalogue. */
export function WindowCataloguePane({ groups, state, onExecute, disabled = false }: { readonly disabled?: boolean; readonly groups: readonly CatalogueGroup[]; readonly state: CatalogueState | undefined; readonly onExecute: (descriptor: ActionDescriptor) => void }): ReactElement {
  return <WindowActionTree sections={buildWindowCatalogueTree(groups, state, onExecute, disabled)} />;
}

/** 🧰️ Slice of the {@link ActionPaneState} the {@link windowActionPaneNode} builder reads. */
export type ActionPaneSlice = Pick<ActionPaneState, "expandedByWindowId" | "stagedArgsByKey" | "activeUtilityByWindowId">;

/**
 * 🧰️ Sibling of {@link utilityBarNode}: resolves a window kind's panel-eligible actions and returns a
 * bound {@link WindowActionPane}, or `undefined` when the window has no panel-eligible action (so the rail
 * chip never renders). Rows render disabled while an active utility gates actions
 * (`allowsActionsWhileActive === false`).
 *
 * 🧹️ Panel-eligible means `inPalette` — the SAME curation `resolveCommands` gives the palette and
 * `buildShellContextMenuItems` gives the shell fallback menu: an app declares its raw dispatch verbs
 * (`worldPointerDown`, `registerBrushMesh`, `targetBrushSuggestions`, …) and the framework declares its reserved
 * ones (`interactionSelect`, `noteShellCommand`, `setActiveUtility`, …) as window actions purely so a
 * surface can dispatch them, and a rail that renders them buries the user's own verbs: the puzzle3d
 * perspective rail carried 96 rows and put `Export` at y=1990 inside an 807 px band, which is what
 * `export-only` could not press (`📓️2026-09-13-wave-B53-nakagin-export-full-run.md` §3).
 */
export function windowActionPaneNode(
  app: AppDefinition,
  windowKind: AppWindowKindDefinition,
  windowId: string,
  actionPane: ActionPaneSlice,
  onAction: (action: ShellInputActionV1) => void,
  dispatch: (action: ShellAction) => void,
  appLabelsOverlay: PluginAppLabelsOverlay = EMPTY_APP_LABELS_OVERLAY,
  terminology: string = UI_TERMINOLOGY_NATIVE,
  locale: string = SHELL_LOCALES[0],
  manifests: readonly { readonly apps: readonly unknown[] }[] = [],
  selectedArtifactKinds?: readonly ArtifactKindChoice[],
  engagement?: WindowEngagement,
  measures?: readonly WindowMeasure[],
): ReactNode {
  const storedUtilityId = actionPane.activeUtilityByWindowId[windowId];
  const activeUtilityId = storedUtilityId === undefined ? windowKind.initialUtilityId : storedUtilityId;
  const activeUtility = activeUtilityId ? (app.utilities ?? []).find((utility) => utility.id === activeUtilityId) : undefined;
  const disabled = Boolean(activeUtility && activeUtility.allowsActionsWhileActive === false);
  const groups = app.scopes?.windowCatalogue ? windowCatalogueGroups(measures) : undefined;
  if (groups) {
    const state = engagement?.controls?.find((control): control is CatalogueState => control.kind === "catalogueState");
    return <WindowCataloguePane disabled={disabled} groups={groups} state={state} onExecute={(descriptor) => onAction(inputActionWithWindowV1(descriptor, windowId))} />;
  }
  const resolvedActions = resolveWindowPaneActionsV1(app, windowKind);
  if (resolvedActions.length === 0) return undefined;
  const actions = resolvedActions.map((action) => ({
    ...action,
    label: resolveAppLabel(appLabelsOverlay, "action", action.id, resolveManifestLabel(action.label, terminology, locale)),
    description: actionDescriptionText(action, terminology, locale),
    args: action.args.map((def) => resolveActionArgDef(def, action.id, appLabelsOverlay, terminology, locale, manifests, selectedArtifactKinds)),
  }));
  return (
    <WindowActionPane
      windowId={windowId}
      controllerId={app.controllerId}
      actions={actions}
      expandedActionId={actionPane.expandedByWindowId[windowId] ?? null}
      stagedArgsByKey={actionPane.stagedArgsByKey}
      disabled={disabled}
      onExpandedChange={(actionId) => dispatch({ type: "SET_ACTION_PANE_EXPANDED", windowId, value: actionId })}
      onStageArg={(actionId, argId, value) => dispatch({ type: "STAGE_ACTION_ARG", windowId, actionId, argId, value })}
      onResetArgs={(actionId) => dispatch({ type: "RESET_ACTION_ARGS", windowId, actionId })}
      onExecute={(descriptor) => onAction(inputActionWithWindowV1(descriptor, windowId))}
      appLabelsOverlay={appLabelsOverlay}
    />
  );
}
//#endregion 🧰️WindowActionPane
//#endregion ShellHelpers
