/** 👕️ In-canvas remote presence overlays — peer cursors, viewport rects, selection chips.
 * Domain-neutral; Board2d / World3d / TextEditor hosts mount this over their surface.
 */
import { useCallback, useContext, useMemo, useSyncExternalStore, type CSSProperties, type ReactElement } from "../⚛️react-port/🟦️.ts";
import { useTranslation } from "@semio-tech/ui-react";
import { LocalDocumentOwnerContext } from "../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import {
  canvasPeerViewportRect,
  canvasPointToScreen,
  orbitPointToScreen,
  peerOverlayLabels,
  peerOverlayPath,
  peersForWindow,
  presenceColorCss,
  type PresencePeerInput
} from "@semio-tech/framework/replication";
import { peerMarksByTargetV1 } from "../👥️peer-marks/🟦️.ts";
import {
  artifactPresenceRosterV1,
  localPresenceActorV1,
  subscribeArtifactPresenceRosterV1,
  subscribeLocalPresenceActorV1,
} from "./🟦️.ts";

export type CanvasPresenceSurfaceV1 = {
  readonly runtimeKey: string | null | undefined;
  readonly windowId: string;
  readonly space: "canvas" | "world" | "geo" | string;
  readonly myActor: string;
  readonly mySurface?: string;
  readonly localColor?: number;
  readonly locale?: string;
  readonly scenePath?: string;
  readonly localCanvas?: { readonly x: number; readonly y: number; readonly zoom: number };
  readonly localOrbit?: {
    readonly position: readonly [number, number, number];
    readonly target: readonly [number, number, number];
    readonly up: readonly [number, number, number];
    readonly fov: number;
  };
  readonly localSizePx?: readonly [number, number];
  readonly objectWorldPositions?: Readonly<Record<string, readonly [number, number, number]>>;
  readonly selectedIds?: readonly string[];
  readonly domain?: string;
  readonly domainWideMarks?: boolean;
};

/** 🪪️ Binds every host publication and peer overlay to its actual live document owner. */
export function usePresenceRuntimeKeyV1(): string | null {
  const owner = useContext(LocalDocumentOwnerContext);
  const subscribe = useCallback((listener: () => void) => owner?.subscribeRetirement(listener) ?? (() => {}), [owner]);
  return useSyncExternalStore(subscribe, () => owner?.active ? owner.identity.runtimeKey : null, () => null);
}

function useArtifactRoster(runtimeKey: string | null | undefined): readonly PresencePeerInput[] {
  return useSyncExternalStore(
    subscribeArtifactPresenceRosterV1,
    () => artifactPresenceRosterV1(runtimeKey) as readonly PresencePeerInput[],
    () => [],
  );
}

function admittedActorId(candidate: string | null | undefined): string | null {
  if (!candidate || candidate === "__local__") return null;
  return candidate;
}

function useLocalPresenceActor(runtimeKey: string | null | undefined, fallback: string): string | null {
  return useSyncExternalStore(
    subscribeLocalPresenceActorV1,
    () => admittedActorId(localPresenceActorV1(runtimeKey)) ?? admittedActorId(fallback),
    () => admittedActorId(fallback),
  );
}

/** 🏠️ Hub-admitted local actor id for host self-exclusion (null until socket-actor). */
export function useLocalPresenceActorIdV1(runtimeKey: string | null | undefined): string | null {
  return useSyncExternalStore(subscribeLocalPresenceActorV1, () => admittedActorId(localPresenceActorV1(runtimeKey)), () => null);
}

/** 👕️ Renders foreign cursors / viewport rects / selection marks for one host surface. */
export function CanvasPresenceOverlayV1(props: CanvasPresenceSurfaceV1): ReactElement | null {
  const roster = useArtifactRoster(props.runtimeKey);
  const myActor = useLocalPresenceActor(props.runtimeKey, props.myActor);
  const { i18n } = useTranslation();
  const locale = props.locale ?? i18n.language;
  const labels = peerOverlayLabels(locale);
  const spec = useMemo(
    () => (myActor ? peersForWindow(roster, props.windowId, props.space, props.mySurface, myActor, props.localColor ?? 0) : { windowId: props.windowId, localColor: props.localColor ?? 0, artifactPeers: [], marks: {} }),
    [roster, props.windowId, props.space, props.mySurface, myActor, props.localColor],
  );
  const scenePath = props.scenePath ?? "scene";
  const domainMarks = useMemo(() => {
    if (props.domain === undefined) return [];
    if (props.domainWideMarks === true) return Object.entries(peerMarksByTargetV1(roster, myActor, props.domain, locale)).flatMap(([id, marks], index) => marks.map((mark) => ({ id, index, mark })));
    return Object.entries(spec.marks[props.domain] ?? {}).flatMap(([id, marks], index) => marks.map((mark) => {
      const name = mark.label;
      const kind = mark.selected ? ("selection" as const) : ("hover" as const);
      return { id, index, mark: { actor: mark.actor, label: name, kind, color: presenceColorCss(mark.color), slot: mark.color ?? 0, description: mark.selected ? labels.selection(name) : labels.hover(name) } };
    }));
  }, [roster, spec, myActor, props.domain, props.domainWideMarks, locale, labels]);
  if (!myActor) return null;
  if (spec.artifactPeers.length === 0 && domainMarks.length === 0) return null;

  const localCanvas = props.localCanvas;
  const localSize = props.localSizePx;

  return (
    <div className="pointer-events-none absolute inset-0 z-[15] overflow-hidden" data-slot="canvas-presence-overlay" data-testid="canvas-presence-overlay" aria-hidden={false}>
      {spec.artifactPeers.map((peer, index) => {
        const color = presenceColorCss(peer.color);
        const nodes: ReactElement[] = [];
        if (peer.view.kind === "canvas" && localCanvas && localSize && peer.pointer) {
          const screen = canvasPointToScreen(localCanvas, localSize, [peer.pointer[0], peer.pointer[1]]);
          const rect = canvasPeerViewportRect(peer.view, peer.size, localCanvas, localSize);
          nodes.push(
            <div
              key={`vp-${peer.actor}-${peer.windowId}`}
              data-ui-path={peerOverlayPath(scenePath, "Camera", index, peer.actor)}
              data-peer-actor={peer.actor}
              data-peer-color={peer.color ?? 0}
              data-peer-viewport=""
              aria-label={labels.viewport(peer.label)}
              style={{
                position: "absolute",
                left: rect[0],
                top: rect[1],
                width: rect[2],
                height: rect[3],
                border: `1.5px solid ${color}`,
                borderRadius: 2,
                opacity: 0.55,
                boxSizing: "border-box",
              }}
            />,
          );
          nodes.push(
            <div
              key={`cur-${peer.actor}-${peer.windowId}`}
              data-ui-path={peerOverlayPath(scenePath, "Cursor", index, peer.actor)}
              data-peer-actor={peer.actor}
              data-peer-color={peer.color ?? 0}
              data-peer-cursor="" data-testid="peer-cursor"
              aria-label={labels.cursor(peer.label)}
              style={{
                position: "absolute",
                left: screen[0],
                top: screen[1],
                transform: "translate(-2px, -2px)",
                width: 10,
                height: 10,
                borderRadius: 999,
                background: color,
                boxShadow: `0 0 0 2px color-mix(in srgb, ${color} 35%, transparent)`,
              } as CSSProperties}
              title={peer.activeTool ? labels.tool(peer.label, peer.activeTool) : peer.label}
              data-peer-active-tool={peer.activeTool ?? ""}
            >
              <span
                style={{
                  position: "absolute",
                  left: 12,
                  top: -2,
                  fontSize: 10,
                  lineHeight: 1.2,
                  padding: "1px 4px",
                                    background: color,
                  color: "white",
                  whiteSpace: "nowrap",
                }}
              >
                {peer.activeTool ? labels.tool(peer.label, peer.activeTool) : peer.label}
              </span>
            </div>,
          );
        } else if (localSize && props.localOrbit && peer.view.kind === "orbit") {
          const eye = orbitPointToScreen(props.localOrbit, localSize, peer.view.position);
          if (eye) {
            nodes.push(
              <div
                key={`cam3-${peer.actor}-${peer.windowId}`}
                data-ui-path={peerOverlayPath(scenePath, "Camera", index, peer.actor)}
                data-peer-actor={peer.actor}
                data-peer-color={peer.color ?? 0}
                data-peer-viewport=""
                role="img"
                aria-label={labels.viewport(peer.label)}
                title={labels.viewport(peer.label)}
                style={{ position: "absolute", left: eye[0] - 8, top: eye[1] - 6, width: 16, height: 12, border: `1.5px solid ${color}`, borderRadius: 2, boxSizing: "border-box" }}
              />,
            );
          }
          const screen = peer.pointer ? orbitPointToScreen(props.localOrbit, localSize, peer.pointer) : null;
          if (screen && peer.pointer) {
            nodes.push(
              <div
                key={`cur3-${peer.actor}-${peer.windowId}`}
                data-ui-path={peerOverlayPath(scenePath, "Cursor", index, peer.actor)}
                data-peer-actor={peer.actor}
                data-peer-color={peer.color ?? 0}
                data-peer-cursor="" data-testid="peer-cursor"
                data-peer-cursor-world=""
                data-peer-hit={`${peer.pointer[0]},${peer.pointer[1]},${peer.pointer[2]}`}
                data-peer-ray-origin={peer.rayOrigin ? `${peer.rayOrigin[0]},${peer.rayOrigin[1]},${peer.rayOrigin[2]}` : ""}
                aria-label={labels.cursor(peer.label)}
                style={{
                  position: "absolute",
                  left: screen[0],
                  top: screen[1],
                  transform: "translate(-50%, -50%)",
                  width: 12,
                  height: 12,
                  borderRadius: 999,
                  background: color,
                  boxShadow: `0 0 0 2px color-mix(in srgb, ${color} 35%, transparent)`,
                } as CSSProperties}
                title={peer.activeTool ? labels.tool(peer.label, peer.activeTool) : peer.label}
                data-peer-active-tool={peer.activeTool ?? ""}
              >
                <span
                  style={{
                    position: "absolute",
                    left: 14,
                    top: -2,
                    fontSize: 10,
                    padding: "1px 4px",
                    background: color,
                    color: "white",
                    whiteSpace: "nowrap",
                  }}
                >
                  {peer.activeTool ? labels.tool(peer.label, peer.activeTool) : peer.label}
                </span>
              </div>,
            );
          }
        }
        return nodes;
      })}
      {domainMarks.map(({ id, index, mark }, position) => {
        const world = props.objectWorldPositions?.[id];
        const projected = world && props.localOrbit && localSize ? orbitPointToScreen(props.localOrbit, localSize, world) : null;
        const selected = mark.kind === "selection";
        return (
          <div
            key={`mark-${mark.kind}-${mark.actor}-${id}`}
            role="note"
            data-ui-path={peerOverlayPath(scenePath, "Marks", index, `${props.domain}:${id}`)}
            data-peer-actor={mark.actor}
            data-peer-marks=""
            data-peer-color={mark.slot}
            data-peer-mark={mark.kind}
            data-peer-placement={projected ? "object" : "chip"}
            data-testid={selected ? "peer-selection" : "peer-hover"}
            data-peer-selection-id={selected ? id : undefined}
            aria-label={mark.description}
            title={mark.description}
            style={
              projected
                ? { position: "absolute", left: projected[0], top: projected[1], transform: "translate(-50%, -50%)", width: 18, height: 18, borderRadius: 4, border: `2px ${selected ? "solid" : "dashed"} ${mark.color}`, boxSizing: "border-box", background: "transparent" }
                : { position: "absolute", right: 8, top: 8 + position * 18, fontSize: 10, padding: "1px 6px", borderRadius: 999, background: mark.color, color: "white", outline: selected ? undefined : "1px dashed white", opacity: selected ? 1 : "var(--peer-mark-hover-opacity, 0.7)" }
            }
          >
            {projected ? null : mark.label.slice(0, 2).toUpperCase()}
          </div>
        );
      })}
    </div>
  );
}

/** ✏️ Peer carets on a text surface: every other actor's `space: "text"` view of this window carries its caret in the
 * editor's WORLD coordinates (the same text lays out identically for every peer), projected through the viewer's own
 * editor camera by `project`; `frame` re-projects after the viewer's own scroll or relayout. */
export function TextPeerCaretsOverlayV1(props: {
  readonly windowId: string;
  readonly project: (world: readonly [number, number]) => { readonly x: number; readonly y: number } | null;
  readonly frame: number;
  readonly lineHeightPx: number;
  readonly locale?: string;
}): ReactElement | null {
  const runtimeKey = usePresenceRuntimeKeyV1();
  const roster = useArtifactRoster(runtimeKey);
  const myActor = useLocalPresenceActor(runtimeKey, "");
  const { i18n } = useTranslation();
  const locale = props.locale ?? i18n.language;
  const labels = peerOverlayLabels(locale);
  const { project, frame } = props;
  const carets = useMemo(
    () =>
      myActor
        ? peersForWindow(roster, props.windowId, "text", undefined, myActor, 0).artifactPeers.flatMap((peer) => {
            const screen = peer.pointer ? project([peer.pointer[0], peer.pointer[1]]) : null;
            const typing = roster.find((candidate) => candidate.actor === peer.actor)?.typing?.find((run) => run.windowId === props.windowId);
            return screen === null || frame < 0 ? [] : [{ peer, screen, typing }];
          })
        : [],
    [roster, myActor, props.windowId, project, frame],
  );
  if (carets.length === 0) return null;
  return (
    <div className="pointer-events-none absolute inset-0 z-[15] overflow-hidden" data-slot="canvas-presence-overlay" data-testid="text-presence-overlay">
      {carets.map(({ peer, screen, typing }, index) => {
        const color = presenceColorCss(peer.color);
        return (
          <div
            key={`caret-${peer.actor}`}
            data-ui-path={peerOverlayPath(`text/${props.windowId}`, "Caret", index, peer.actor)}
            data-peer-actor={peer.actor}
            data-peer-color={peer.color ?? 0}
            data-peer-cursor="" data-peer-caret="" data-testid="peer-caret"
            aria-label={labels.caret(peer.label)}
            style={{ position: "absolute", left: screen.x, top: screen.y, width: 2, height: props.lineHeightPx, background: color } as CSSProperties}
          >
            <span style={{ position: "absolute", left: 3, top: -props.lineHeightPx * 0.75, fontSize: 10, lineHeight: 1.2, padding: "1px 4px", background: color, color: "white", whiteSpace: "nowrap" }}>{peer.label}</span>
            {typing && (typing.insert !== "" || typing.deleted !== "") ? (
              <span
                data-testid="peer-typing"
                data-peer-typing=""
                aria-label={labels.typing(peer.label, typing.insert, typing.deleted)}
                style={{ position: "absolute", left: 3, top: props.lineHeightPx * 0.15, maxWidth: "24rem", overflow: "hidden", textOverflow: "ellipsis", fontSize: 11, lineHeight: 1.3, padding: "0 3px", border: `1px dashed ${color}`, background: "var(--background, white)", color, whiteSpace: "pre", opacity: 0.85 }}
              >
                {typing.deleted !== "" ? <s>{typing.deleted}</s> : null}
                {typing.insert}
              </span>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}
