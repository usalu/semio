/** 🧭️ Where a node-graph surface is inside its clusters: the hook that keeps the open path and one camera per level for this surface, and the path bar that leads back.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | the cluster level}.
 */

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

const BAR_BUTTON = "whitespace-nowrap px-1 py-0.5 hover:bg-active-base aria-[current=page]:font-medium disabled:opacity-50";

/** 🎚️ One stepper through the items or rounds of a level; `more` says a repeat goes on past the last known round. */
function Stepper({ label, previous, next, at, count, more, onStep }: { readonly label: string; readonly previous: string; readonly next: string; readonly at: number; readonly count: number; readonly more: boolean; readonly onStep: (at: number) => void }) {
  if (count <= 1 && !more) return null;
  return (
    <span className="flex items-center gap-1">
      <button type="button" className={BAR_BUTTON} aria-label={previous} disabled={at === 0} onClick={() => onStep(at - 1)}>
        ‹
      </button>
      <output aria-live="polite" className="whitespace-nowrap">{`${label} ${at + 1}/${count}${more ? "+" : ""}`}</output>
      <button type="button" className={BAR_BUTTON} aria-label={next} disabled={at >= count - 1} onClick={() => onStep(at + 1)}>
        ›
      </button>
    </span>
  );
}

/** 🔌️ The ports of one side by name: rename with Enter, reorder with Alt+Arrow or the buttons, switch between value and list, remove. */
function PortList({ side, title, rows, labels, changePort }: { readonly side: PortChange["side"]; readonly title: string; readonly rows: readonly ClusterPortRow[]; readonly labels: ClusterPathLabels; readonly changePort: (change: PortChange) => void }) {
  return (
    <fieldset className="flex flex-col gap-0.5">
      <legend className="font-medium">{title}</legend>
      <ul>
        {rows.map((port, at) => {
          const move = (to: number) => {
            if (to >= 0 && to < rows.length) changePort({ side, change: "move", port: port.id, value: String(to) });
          };
          const rename = (field: HTMLInputElement) => {
            const value = field.value.trim();
            if (value === "" || value === port.name) field.value = port.name;
            else changePort({ side, change: "rename", port: port.id, value });
          };
          return (
            <li key={port.id} className="flex items-center gap-1">
              <input
                key={port.name}
                defaultValue={port.name}
                aria-label={`${labels.portName}: ${port.name}`}
                className="w-28 rounded border border-border bg-background px-1"
                onBlur={(event) => rename(event.currentTarget)}
                onKeyDown={(event) => {
                  event.stopPropagation();
                  if (event.key === "Enter") rename(event.currentTarget);
                  else if (event.key === "Escape") event.currentTarget.value = port.name;
                  else if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
                    event.preventDefault();
                    move(at + (event.key === "ArrowUp" ? -1 : 1));
                  }
                }}
              />
              <label className="flex items-center gap-0.5">
                <input type="checkbox" checked={port.list} aria-label={`${labels.list}: ${port.name}`} onChange={(event) => changePort({ side, change: "type", port: port.id, value: event.currentTarget.checked ? "list" : "value" })} />
                {labels.list}
              </label>
              <button type="button" className={BAR_BUTTON} aria-label={`${labels.moveUp}: ${port.name}`} disabled={at === 0} onClick={() => move(at - 1)}>
                ↑
              </button>
              <button type="button" className={BAR_BUTTON} aria-label={`${labels.moveDown}: ${port.name}`} disabled={at === rows.length - 1} onClick={() => move(at + 1)}>
                ↓
              </button>
              <button type="button" className={BAR_BUTTON} aria-label={`${labels.remove}: ${port.name}`} onClick={() => changePort({ side, change: "remove", port: port.id })}>
                ✕
              </button>
            </li>
          );
        })}
      </ul>
    </fieldset>
  );
}

export function ClusterPathBar({ levels, editable, labels }: { readonly levels: Pick<ClusterLevels, "crumbs" | "show" | "pick" | "page" | "showPick" | "cancel" | "ports" | "changePort">; readonly editable: boolean; readonly labels: ClusterPathLabels }) {
  const { crumbs, show, pick, page, showPick, cancel, ports, changePort } = levels;
  const [listed, setListed] = useState(false);
  const stale = page !== null && page.items > 0 && (Math.min(pick.item, page.items - 1) !== page.item || (pick.round < page.rounds && pick.round !== page.round));
  const waiting = page !== null && !page.halted && (page.loading || stale);
  if (crumbs.length === 0) return null;
  return (
    <nav aria-label={labels.path} data-graph-cluster-path="" className="absolute left-2 top-2 z-50 flex max-w-[calc(100%-1rem)] flex-wrap items-center gap-1 rounded border border-border bg-background px-1 text-xs text-foreground" onPointerDown={(event) => event.stopPropagation()}>
      <ol className="flex items-center gap-1">
        {[{ id: "", name: labels.root }, ...crumbs].map((crumb, depth) => (
          <li key={crumb.id} className="flex items-center gap-1">
            {depth > 0 ? <span aria-hidden="true">›</span> : null}
            <button type="button" className={BAR_BUTTON} aria-current={depth === crumbs.length ? "page" : undefined} onClick={() => show(depth)}>
              {crumb.name}
            </button>
          </li>
        ))}
      </ol>
      {page ? (
        <>
          <Stepper label={labels.item} previous={labels.previousItem} next={labels.nextItem} at={Math.min(pick.item, Math.max(page.items - 1, 0))} count={page.items} more={false} onStep={(item) => showPick({ item, round: 0 })} />
          <Stepper label={labels.round} previous={labels.previousRound} next={labels.nextRound} at={Math.min(pick.round, Math.max(page.rounds - 1, 0))} count={page.rounds} more={page.more} onStep={(round) => showPick({ item: pick.item, round })} />
        </>
      ) : null}
      {waiting ? (
        <span role="status" className="flex items-center gap-1 whitespace-nowrap">
          {labels.loading}
          {page.total > 1 ? <progress aria-label={labels.loading} className="w-16" value={page.done} max={page.total} /> : null}
          <button type="button" className={BAR_BUTTON} onClick={cancel}>
            {labels.cancel}
          </button>
        </span>
      ) : null}
      {editable ? (
        <>
          <button type="button" className={BAR_BUTTON} onClick={() => changePort({ side: "input", change: "add" })}>
            {labels.addInput}
          </button>
          <button type="button" className={BAR_BUTTON} onClick={() => changePort({ side: "output", change: "add" })}>
            {labels.addOutput}
          </button>
          <button type="button" className={BAR_BUTTON} aria-expanded={listed} onClick={() => setListed(!listed)}>
            {labels.ports}
          </button>
          {listed ? (
            <div className="absolute left-0 top-full z-50 flex max-h-64 flex-col gap-1 overflow-auto rounded border border-border bg-background p-1">
              <PortList side="input" title={labels.inputs} rows={ports.inputs} labels={labels} changePort={changePort} />
              <PortList side="output" title={labels.outputs} rows={ports.outputs} labels={labels} changePort={changePort} />
            </div>
          ) : null}
        </>
      ) : (
        <span className="whitespace-nowrap text-muted-foreground">{labels.readOnly}</span>
      )}
    </nav>
  );
}
