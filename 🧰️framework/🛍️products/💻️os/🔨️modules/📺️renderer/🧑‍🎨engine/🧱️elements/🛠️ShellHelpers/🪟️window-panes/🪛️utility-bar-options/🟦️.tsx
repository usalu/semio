/** 🪛️ Window panes, utility bar options: the options of the selection utility and the utility bar node. */
import { type ActionDescriptor, SET_ACTIVE_UTILITY_ACTION_ID, type UtilityNode } from "@semio-tech/framework";
import { Icon, SharedBorderRow, SharedBorderRowLabel, ToggleGroup, useLabel, useShellScope } from "@semio-tech/ui-react";
import { type ReactNode, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { groupUtilityNodesByCategory, UTILITY_CATEGORIES, UtilityTree } from "../../../🎛️UtilityTree/🟦️.tsx";

//#region ShellHelpers
/** 🔢️ `generation` is the window's utility register generation this picker rendered — stamped as `expectedGeneration` on its `setActiveUtility` press (`🎯️input-ledger` L3); absent, the press is an unconditional write (a legacy call site). */
export function SelectionUtilityOptions({ activeUtilityId, windowId, onAction, generation, declaredUtilityIds }: { readonly activeUtilityId: string | undefined; readonly windowId: string; readonly onAction: (action: ActionDescriptor) => void; readonly generation?: number; readonly declaredUtilityIds: readonly string[] }) {
  const methodLabel = useLabel("ui.selection.method");
  const modeLabel = useLabel("ui.selection.mode");
  const rectangleLabel = useLabel("ui.selection.rectangle");
  const lassoLabel = useLabel("ui.selection.lasso");
  const selectiveLabel = useLabel("ui.selection.selective");
  const additiveLabel = useLabel("ui.selection.additive");
  const subtractiveLabel = useLabel("ui.selection.subtractive");
  const invertiveLabel = useLabel("ui.selection.invertive");
  const methods = (["rectangle", "lasso"] as const).flatMap(method => {
    const utilityId = selectionMethodUtilityId(method, declaredUtilityIds);
    return utilityId ? [{ value: method, icon: <Icon icon={method === "lasso" ? "lasso" : "square-dashed"} size="small" />, text: method === "lasso" ? lassoLabel : rectangleLabel }] : [];
  });
  const selectionMethod = activeUtilityId === "selectLasso" ? "lasso" : activeUtilityId === "select" || activeUtilityId === "selectMarquee" ? "rectangle" : "";
  const selectionStore = useShellScope().selection(windowId);
  const selectionMode = useSyncExternalStore(selectionStore.subscribe, selectionStore.get, selectionStore.get);

  const handleMethodChange = (method: "rectangle" | "lasso") => {
    const utilityId = selectionMethodUtilityId(method, declaredUtilityIds);
    if (!utilityId) return;
    onAction({
      controllerId: "window",
      action: SET_ACTIVE_UTILITY_ACTION_ID,
      args: { windowId, utilityId, ...(generation === undefined ? {} : { expectedGeneration: generation }) },
    });
  };

  return (
    <SharedBorderRow wrap className="w-full max-w-full">
      {methods.length > 0 && (
        <SharedBorderRow framed={false} data-shared-border-cell="" className="min-w-0 flex-[1_1_12rem]">
          <SharedBorderRowLabel width="auto">{methodLabel}</SharedBorderRowLabel>
          <ToggleGroup wrap kind="single" semantics="radio" aria-label={methodLabel} className="h-auto min-w-0 flex-1 flex-wrap" value={selectionMethod} items={methods}
            onValueChange={value => {
              if (value === "rectangle" || value === "lasso") handleMethodChange(value);
            }}
          />
        </SharedBorderRow>
      )}
      <SharedBorderRow framed={false} data-shared-border-cell="" className="min-w-0 flex-[1_1_12rem]">
        <SharedBorderRowLabel width="auto">{modeLabel}</SharedBorderRowLabel>
        <ToggleGroup
          wrap
          kind="single"
          semantics="radio"
          aria-label={modeLabel}
          className="h-auto min-w-0 flex-1 flex-wrap"
          value={selectionMode}
          onValueChange={(val) => {
            if (val === "replace" || val === "additive" || val === "subtractive" || val === "invertive") {
              selectionStore.set(val);
            }
          }}
          items={[
            { value: "replace", icon: "mouse-pointer", text: selectiveLabel },
            { value: "additive", icon: "plus", text: additiveLabel },
            { value: "subtractive", icon: "minus", text: subtractiveLabel },
            { value: "invertive", icon: { kind: "emoji", emoji: "🔄" }, text: invertiveLabel },
          ]}
        />
      </SharedBorderRow>
    </SharedBorderRow>
  );
}

/** 🔲️ Resolves only methods declared by the owning window. */
export function selectionMethodUtilityId(method: "rectangle" | "lasso", declaredUtilityIds: readonly string[]): string | undefined {
  const candidates = method === "lasso" ? ["selectLasso"] : ["select", "selectMarquee"];
  return candidates.find(id => declaredUtilityIds.includes(id));
}

/** 🎚️ Selectable methods exclude disabled branches and non-toggle nodes. */
export function enabledUtilityToggleIds(nodes: readonly UtilityNode[]): string[] {
  return nodes.flatMap(node => node.disabled ? [] : node.kind === "collection" ? enabledUtilityToggleIds(node.children) : node.kind === "toggle" ? [node.id] : []);
}

/** 🧺️ Every utility id in a node tree, leaves and groups alike. */
export function utilityNodeTreeIds(nodes: readonly UtilityNode[]): string[] {
  return nodes.flatMap((node) => (node.kind === "collection" ? [node.id, ...utilityNodeTreeIds(node.children)] : [node.id]));
}

/** 🎓️ Whether a utility node tree has a node (leaf or group) with the given id anywhere in it — used
 * to decide if this window's utility bar is the one an introduction step's `Utility` anchor targets. */
export function utilityNodeTreeContainsId(nodes: readonly UtilityNode[], targetId: string): boolean {
  return nodes.some((node) => node.id === targetId || (node.kind === "collection" && utilityNodeTreeContainsId(node.children, targetId)));
}

export function utilityBarNode(utilities: readonly UtilityNode[] | undefined, windowId: string, onAction: (action: ActionDescriptor) => void, revealUtilityId?: string | null, utilityOptions?: ReactNode): ReactNode {
  if (!utilities?.length && !utilityOptions) return undefined;
  const categories = groupUtilityNodesByCategory(utilities ?? [], UTILITY_CATEGORIES);
  if (!categories.length && !utilityOptions) return undefined;
  const grouped: UtilityNode[] = [];
  for (const category of categories) {
    const children = category.kind === "collection" && category.id === category.category ? category.children : [category];
    for (const child of children) {
      if (child.kind === "collection" && (child.id === "group:Select" || child.id === "group:selection") && !child.disabled) grouped.push(...child.children);
      else grouped.push(child);
    }
  }
  return <UtilityTree id={`ui.utilities.${windowId}`} utilities={grouped} onAction={onAction} direction="up" revealUtilityId={revealUtilityId} utilityOptions={utilityOptions} renderSelectionOptions={({ activeUtilityId, generation }) => <SelectionUtilityOptions activeUtilityId={activeUtilityId} windowId={windowId} onAction={onAction} generation={generation} declaredUtilityIds={enabledUtilityToggleIds(grouped)} />} />;
}
//#endregion ShellHelpers
