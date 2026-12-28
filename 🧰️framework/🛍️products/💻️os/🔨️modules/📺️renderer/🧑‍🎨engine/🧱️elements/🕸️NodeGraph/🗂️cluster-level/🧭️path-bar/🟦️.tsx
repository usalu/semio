/** 🧭️ Where a node-graph surface is inside its clusters: the hook that keeps the open path and one camera per level for this surface, and the path bar that leads back.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | the cluster level}.
 */

import { SharedBorderRow } from "@semio-tech/ui-react";
import { withoutAnnotations } from "../../🗒️annotations/🟦️.ts";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { nodeGraphActions, type ActionDescriptor, type NodeGraphOperatorRecord, type NodeGraphScene } from "@semio-tech/framework";
import { clampGraphZoom } from "../../🎥️camera/🟦️.ts";
import { openedPath, requestedLevel } from "../📞️functions/🟦️.ts";
import { CLUSTER_LEVEL_SEPARATOR, clusterLevel, documentFunctions, levelFocus, levelSelection, type ClusterCrumb, type ClusterPage, type ClusterPick, type ClusterPortRow, type ClusterPorts, type DocumentFunction } from "../🟦️.ts";

export type ClusterLevels = {
  readonly scene: NodeGraphScene | undefined;
  readonly crumbs: readonly ClusterCrumb[];
  readonly onAction: (action: ActionDescriptor) => void;
  readonly functions: readonly DocumentFunction[];
  readonly open: (nodeId: string) => void;
  readonly show: (depth: number) => void;
  readonly pick: ClusterPick;
  readonly page: ClusterPage | null;
  readonly showPick: (pick: ClusterPick) => void;
  readonly cancel: () => void;
  readonly ports: ClusterPorts;
  readonly changePort: (change: PortChange) => void;
};

/** 🔌️ One change of an input or output of the open cluster; `value` is a name, a position or `value`/`list`. */
export type PortChange = { readonly side: "input" | "output"; readonly change: "add" | "rename" | "move" | "remove" | "type"; readonly port?: string; readonly value?: string };

const NO_PORTS: ClusterPorts = { inputs: [], outputs: [] };

const FIRST: ClusterPick = { item: 0, round: 0 };

/** 🔁️ A surface action of an opened level as the document understands it: edits name the level, the rest passes unchanged. */
function actionInLevel(action: ActionDescriptor, path: readonly string[]): ActionDescriptor {
  const args = (action.args ?? {}) as Record<string, unknown>;
  const edit = (operations: unknown): ActionDescriptor => ({ ...action, action: nodeGraphActions.edit, args: { surfaceId: args.surfaceId, operations, path } });
  if (action.action === nodeGraphActions.edit) return { ...action, args: { ...args, path } };
  if (action.action === "addWidget") {
    const { kind, neuronKind = "", x, y } = args;
    return edit([{ operation: "insert", kind, neuronKind, x, y }]);
  }
  if (action.action === "patchFlowWidgets") return edit((args.widgetIds as string[]).map((nodeId) => ({ operation: "setNodeParam", nodeId, key: args.field === "text" ? "value" : args.field === "src" ? "dataUrl" : args.field, value: args.value })));
  if (action.action === "setPreviewOff") return { ...action, args: { ...args, ids: (args.ids as string[]).map((id) => [...path, id].join(CLUSTER_LEVEL_SEPARATOR)) } };
  return action;
}

/** 🪜️ The scene of the open level. Inside a cluster an edit leaves the surface naming the path it acts in; the camera stays here, and the guest learns which level and which
 * item and round are shown so it publishes their values. */
export function useClusterLevels(scene: NodeGraphScene | undefined, operators: readonly NodeGraphOperatorRecord[] | undefined, onAction: (action: ActionDescriptor) => void, controllerId = "", surfaceId = ""): ClusterLevels {
  const [steps, setSteps] = useState<readonly (ClusterPick & { readonly id: string })[]>([]);
  const cameras = useRef(new Map<string, NodeGraphScene["viewport"]>());
  const level = useMemo(() => {
    for (let depth = steps.length; scene && depth > 0; depth--) {
      const found = clusterLevel(scene, steps.slice(0, depth).map((step) => step.id), operators ?? []);
      if (found) return found;
    }
    return null;
  }, [scene, steps, operators]);
  const crumbs = level?.crumbs ?? [];
  const key = JSON.stringify(crumbs.map((crumb) => crumb.id));
  const [focused, setFocused] = useState(0);
  const viewed = useMemo(() => (level ? { ...level.scene, capabilitiesJson: withoutAnnotations(level.scene.capabilitiesJson), viewport: cameras.current.get(key) ?? level.scene.viewport } : scene && { ...scene, selection: levelSelection(scene.selection, []) }), [level, scene, key, focused]);
  const count = steps.at(-1)?.count;
  const view = JSON.stringify({ path: steps.map((step) => step.id), picks: steps.map(({ item, round }) => ({ item, round })), ...(count ? { count } : {}) });
  const published = useRef(JSON.stringify({ path: [], picks: [] }));
  const requested = requestedLevel(scene?.capabilitiesJson);
  const handled = useRef<string | null>(null);
  useEffect(() => {
    if (requested !== handled.current) {
      handled.current = requested;
      if (requested !== null) {
        published.current = "";
        setSteps((current) => (JSON.parse(requested) as string[]).map((id, depth) => (current[depth]?.id === id ? current[depth]! : { id, ...FIRST })));
        return;
      }
    }
    if (view === published.current) return;
    published.current = view;
    onAction({ controllerId, action: "setClusterView", args: { surfaceId, view: JSON.parse(view) } });
  }, [view, steps, requested, onAction, controllerId, surfaceId]);
  const functions = useMemo(() => documentFunctions(scene?.hostSnapshotJson), [scene?.hostSnapshotJson]);
  const open = useCallback(
    (nodeId: string) => {
      const path = JSON.parse(key) as string[];
      const target = openedPath(functions, viewed?.hostSnapshotJson, path, nodeId);
      setSteps((current) => target.map((id, depth) => (depth < path.length && path[depth] === id ? current[depth]! : { id, ...FIRST })));
    },
    [key, functions, viewed],
  );
  const show = useCallback((depth: number) => setSteps((current) => current.slice(0, depth)), []);
  const showPick = useCallback((pick: ClusterPick) => setSteps((current) => current.map((step, depth) => (depth === current.length - 1 ? { id: step.id, ...pick } : step))), []);
  const levelAction = useCallback(
    (action: ActionDescriptor) => {
      const { viewport } = (action.args ?? {}) as { readonly viewport?: NodeGraphScene["viewport"] };
      if (action.action === "focusSelection") {
        const size = [...document.querySelectorAll("[data-surface-id]")].find((element) => element.getAttribute("data-surface-id") === surfaceId)?.getBoundingClientRect();
        const camera = levelFocus(level?.scene.nodes ?? [], level?.scene.selection ?? [], size?.width ? size : { width: 800, height: 600 });
        if (!camera) return;
        cameras.current.set(key, { ...camera, zoom: clampGraphZoom(camera.zoom) });
        setFocused((count) => count + 1);
      } else if (action.action !== nodeGraphActions.viewport) onAction(actionInLevel(action, JSON.parse(key) as string[]));
      else if (viewport) cameras.current.set(key, viewport);
    },
    [key, level, onAction, surfaceId],
  );
  const changePort = useCallback(
    ({ side, change, port, value = "" }: PortChange) => {
      const path = JSON.parse(key) as string[];
      const parent = path.slice(0, -1);
      const operation = { operation: "setNodeParam", nodeId: path.at(-1), key: ["port", change, side, ...(port === undefined ? [] : [port])].join(":"), value };
      onAction({ controllerId, action: nodeGraphActions.edit, args: { surfaceId, operations: [operation], ...(parent.length ? { path: parent } : {}) } });
    },
    [key, onAction, controllerId, surfaceId],
  );
  const cancel = useCallback(() => onAction({ controllerId, action: "flowEvalCancel", args: { surfaceId } }), [onAction, controllerId, surfaceId]);
  const last = steps[crumbs.length - 1];
  return { scene: viewed, crumbs, onAction: level ? levelAction : onAction, functions, open, show, pick: last ? { item: last.item, round: last.round } : FIRST, page: level?.page ?? null, showPick, cancel, ports: level?.ports ?? NO_PORTS, changePort };
}

export type ClusterPathLabels = { readonly path: string; readonly root: string; readonly readOnly: string; readonly addInput: string; readonly addOutput: string; readonly item: string; readonly previousItem: string; readonly nextItem: string; readonly round: string; readonly previousRound: string; readonly nextRound: string; readonly loading: string; readonly cancel: string; readonly ports: string; readonly inputs: string; readonly outputs: string; readonly portName: string; readonly list: string; readonly moveUp: string; readonly moveDown: string; readonly remove: string };

const BAR_BUTTON = "min-h-11 min-w-11 flex-auto px-2 [overflow-wrap:anywhere] hover:bg-active-base aria-[current=page]:font-medium disabled:opacity-50";

/** 🎚️ One stepper through the items or rounds of a level; `more` says a repeat goes on past the last known round. */
function Stepper({ label, previous, next, at, count, more, onStep }: { readonly label: string; readonly previous: string; readonly next: string; readonly at: number; readonly count: number; readonly more: boolean; readonly onStep: (at: number) => void }) {
  if (count <= 1 && !more) return null;
  return (
    <SharedBorderRow as="span" framed={false} className="min-w-0 flex-auto">
      <button type="button" data-shared-border-cell="" className={BAR_BUTTON} aria-label={previous} disabled={at === 0} onClick={() => onStep(at - 1)}>
        ‹
      </button>
      <output data-shared-border-cell="" aria-live="polite" className="flex min-w-0 flex-auto items-center justify-center px-1 [overflow-wrap:anywhere]">{`${label} ${at + 1}/${count}${more ? "+" : ""}`}</output>
      <button type="button" data-shared-border-cell="" className={BAR_BUTTON} aria-label={next} disabled={at >= count - 1} onClick={() => onStep(at + 1)}>
        ›
      </button>
    </SharedBorderRow>
  );
}

function PortName({ name, label, dismiss, move, rename }: { readonly name: string; readonly label: string; readonly dismiss: () => void; readonly move: (delta: number) => void; readonly rename: (value: string) => void }) {
  const submitted = useRef(name);
  const commit = (field: HTMLInputElement) => {
    const value = field.value.trim() || submitted.current;
    field.value = value;
    if (submitted.current === value) return;
    submitted.current = value;
    rename(value);
  };
  return (
    <input
      defaultValue={name}
      aria-label={`${label}: ${name}`}
      data-shared-border-cell=""
      className="min-h-11 min-w-0 flex-[1_1_9rem] bg-background px-2"
      onBlur={(event) => commit(event.currentTarget)}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.defaultPrevented || event.nativeEvent.isComposing) return;
        if (event.key === "Enter" || event.key === "Escape") {
          event.preventDefault();
          if (event.key === "Enter") commit(event.currentTarget);
          else if (event.currentTarget.value !== submitted.current) event.currentTarget.value = submitted.current;
          else dismiss();
        } else if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
          event.preventDefault();
          move(event.key === "ArrowUp" ? -1 : 1);
        }
      }}
    />
  );
}

/** 🔌️ The ports of one side by name: rename with Enter, reorder with Alt+Arrow or the buttons, switch between value and list, remove. */
function PortList({ side, title, rows, labels, changePort, dismiss }: { readonly dismiss: () => void; readonly side: PortChange["side"]; readonly title: string; readonly rows: readonly ClusterPortRow[]; readonly labels: ClusterPathLabels; readonly changePort: (change: PortChange) => void }) {
  return (
    <fieldset className="m-0 min-w-0 p-0">
      <legend data-shared-border-cell="" className="w-full px-2 py-1 font-medium">{title}</legend>
      <ul>
        {rows.map((port, at) => {
          const move = (to: number) => {
            if (to >= 0 && to < rows.length) changePort({ side, change: "move", port: port.id, value: String(to) });
          };
          return (
            <SharedBorderRow as="li" framed={false} key={port.id} wrap>
              <PortName key={port.name} name={port.name} label={labels.portName} dismiss={dismiss} move={(delta) => move(at + delta)} rename={(value) => changePort({ side, change: "rename", port: port.id, value })} />
              <label data-shared-border-cell="" className="flex min-h-11 min-w-11 flex-auto items-center justify-center px-2 [overflow-wrap:anywhere]">
                <input type="checkbox" checked={port.list} aria-label={`${labels.list}: ${port.name}`} onChange={(event) => changePort({ side, change: "type", port: port.id, value: event.currentTarget.checked ? "list" : "value" })} />
                <span className="ps-1">{labels.list}</span>
              </label>
              <button type="button" data-shared-border-cell="" className={BAR_BUTTON} aria-label={`${labels.moveUp}: ${port.name}`} disabled={at === 0} onClick={() => move(at - 1)}>
                ↑
              </button>
              <button type="button" data-shared-border-cell="" className={BAR_BUTTON} aria-label={`${labels.moveDown}: ${port.name}`} disabled={at === rows.length - 1} onClick={() => move(at + 1)}>
                ↓
              </button>
              <button type="button" data-shared-border-cell="" className={BAR_BUTTON} aria-label={`${labels.remove}: ${port.name}`} onClick={() => changePort({ side, change: "remove", port: port.id })}>
                ✕
              </button>
            </SharedBorderRow>
          );
        })}
      </ul>
    </fieldset>
  );
}

type ClusterPathProps = { readonly levels: Pick<ClusterLevels, "crumbs" | "show" | "pick" | "page" | "showPick" | "cancel" | "ports" | "changePort">; readonly editable: boolean; readonly labels: ClusterPathLabels };

export function ClusterPathBar(props: ClusterPathProps) {
  const path = props.levels.crumbs.map(({ id }) => id);
  return path.length ? <ClusterPathControls key={JSON.stringify([props.editable, path])} {...props} /> : null;
}

function ClusterPathControls({ levels, editable, labels }: ClusterPathProps) {
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = React.useId();
  const dismiss = () => {
    setListed(false);
    trigger.current?.focus();
  };
  const { crumbs, show, pick, page, showPick, cancel, ports, changePort } = levels;
  const [listed, setListed] = useState(false);
  const stale = page !== null && page.items > 0 && (Math.min(pick.item, page.items - 1) !== page.item || (pick.round < page.rounds && pick.round !== page.round));
  const waiting = page !== null && !page.halted && (page.loading || stale);
  return (
    <SharedBorderRow
      as="nav"
      orientation="vertical"
      aria-label={labels.path}
      data-graph-cluster-path=""
      framed={false}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (listed && event.key === "Escape" && !event.nativeEvent.isComposing && !event.defaultPrevented) {
          event.preventDefault();
          dismiss();
        }
      }}
    >
      <SharedBorderRow as="ol" framed={false} wrap>
        {[{ id: "", name: labels.root }, ...crumbs].map((crumb, depth) => (
          <li key={depth} data-shared-border-cell="" className="flex min-w-0 flex-auto items-center">
            {depth > 0 ? <span aria-hidden="true">›</span> : null}
            <button type="button" className={BAR_BUTTON} aria-current={depth === crumbs.length ? "page" : undefined} onClick={() => show(depth)}>
              {crumb.name}
            </button>
          </li>
        ))}
      </SharedBorderRow>
      <SharedBorderRow framed={false} wrap>
        {page ? (
          <>
            <Stepper label={labels.item} previous={labels.previousItem} next={labels.nextItem} at={Math.min(pick.item, Math.max(page.items - 1, 0))} count={page.items} more={false} onStep={(item) => showPick({ item, round: 0 })} />
            <Stepper label={labels.round} previous={labels.previousRound} next={labels.nextRound} at={Math.min(pick.round, Math.max(page.rounds - 1, 0))} count={page.rounds} more={page.more} onStep={(round) => showPick({ item: pick.item, round })} />
          </>
        ) : null}
        {waiting ? (
          <>
            <span role="status" data-shared-border-cell="" className="flex min-w-0 flex-auto flex-wrap items-center px-1 [overflow-wrap:anywhere]">
              {labels.loading}
              {page.total > 1 ? <progress aria-label={labels.loading} className="w-16" value={page.done} max={page.total} /> : null}
            </span>
            <button type="button" data-shared-border-cell="" className={BAR_BUTTON} onClick={cancel}>
              {labels.cancel}
            </button>
          </>
        ) : null}
        {editable ? (
          <>
            <button type="button" data-shared-border-cell="" className={BAR_BUTTON} onClick={() => changePort({ side: "input", change: "add" })}>
              {labels.addInput}
            </button>
            <button type="button" data-shared-border-cell="" className={BAR_BUTTON} onClick={() => changePort({ side: "output", change: "add" })}>
              {labels.addOutput}
            </button>
            <button type="button" data-shared-border-cell="" className={BAR_BUTTON} ref={trigger} aria-controls={panel} aria-expanded={listed} onClick={() => setListed(!listed)}>
              {labels.ports}
            </button>
          </>
        ) : (
          <span data-shared-border-cell="" className="flex items-center px-2 text-muted-foreground">{labels.readOnly}</span>
        )}
      </SharedBorderRow>
      {editable && (
        <div id={panel} hidden={!listed}>
          {listed && (["input", "output"] as const).map((side) => (
            <PortList key={side} side={side} title={side === "input" ? labels.inputs : labels.outputs} rows={side === "input" ? ports.inputs : ports.outputs} labels={labels} changePort={changePort} dismiss={dismiss} />
          ))}
        </div>
      )}
    </SharedBorderRow>
  );
}
