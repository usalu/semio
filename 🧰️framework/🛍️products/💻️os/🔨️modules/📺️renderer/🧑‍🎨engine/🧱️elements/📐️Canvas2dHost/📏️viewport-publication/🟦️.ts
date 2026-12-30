/** 📏️ Publishes viewport measurements for the exact document and pane lifetime. */
import type { ActionDescriptor, ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import type { ShellInputActionV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import type { WasmCanvasViewport } from "@semio-tech/framework/canvas/react-renderer";
import { useCallback, useEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { useLocalDocumentOwnerV1, type LocalDocumentOwnerV1 } from "../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";

export const CANVAS_VIEWPORT_ACTION = "canvasViewport";

type Measurement = Readonly<{ cssWidth: number; cssHeight: number; dpr: number }>;
type Viewport = Measurement | null;
type SendViewport = (viewport: Viewport, sequence: number) => void | Promise<unknown>;

function sameMeasurement(previous: Viewport | undefined, next: Viewport): boolean {
  if (!previous || !next) return previous === next;
  return previous.cssWidth === next.cssWidth && previous.cssHeight === next.cssHeight && previous.dpr === next.dpr;
}

type ViewportOwner = {
  sequence: number;
  panes: Map<string, ReturnType<typeof createPanePublisher>>;
};

const viewportOwners = new WeakMap<LocalDocumentOwnerV1, ViewportOwner>();

function createPanePublisher(owner: LocalDocumentOwnerV1, state: ViewportOwner, idle: () => void) {
  let mounted: SendViewport | undefined;
  let sending = false;
  let issued = false;
  let pending: { viewport: Viewport; send: SendViewport } | undefined;
  let published: Viewport | undefined;

  const publish = async (): Promise<void> => {
    if (sending) return;
    if (!owner.active) pending = undefined;
    const next = pending;
    pending = undefined;
    if (next === undefined || sameMeasurement(published, next.viewport) || state.sequence === Number.MAX_SAFE_INTEGER) {
      if (!mounted) idle();
      return;
    }
    const sequence = ++state.sequence;
    issued = true;
    sending = true;
    try {
      const outcome = await next.send(next.viewport, sequence);
      if (outcome === undefined || (outcome as { kind?: string })?.kind === "applied") published = next.viewport;
    } catch {
      published = undefined;
    } finally {
      sending = false;
      if (pending !== undefined) void publish();
      else if (!mounted) idle();
    }
  };

  return (send: SendViewport) => {
    mounted = send;
    pending = undefined;
    return {
      offer(viewport: Viewport) {
        if (mounted !== send || !owner.active) return;
        pending = { viewport, send };
        void publish();
      },
      close() {
        if (mounted !== send) return;
        mounted = undefined;
        pending = owner.active && (sending || issued && published !== null) ? { viewport: null, send } : undefined;
        void publish();
      },
    };
  };
}

function mountPanePublisher(owner: LocalDocumentOwnerV1, windowId: string, send: SendViewport) {
  let state = viewportOwners.get(owner);
  if (!state) {
    state = { sequence: 0, panes: new Map() };
    viewportOwners.set(owner, state);
  }
  const panes = state.panes;
  let publisher = panes.get(windowId);
  if (!publisher) {
    publisher = createPanePublisher(owner, state, () => panes.delete(windowId));
    panes.set(windowId, publisher);
  }
  return publisher(send);
}

export function useCanvasViewportPublication(
  windowId: string | null,
  controllerId: string,
  enabled: boolean,
  onAction: (action: ActionDescriptor, lifecycle?: ActionDispatchLifecycleV1) => void | Promise<unknown>,
): (viewport: WasmCanvasViewport) => void {
  const owner = useLocalDocumentOwnerV1();
  const measured = useRef<{ windowId: string; value: Viewport } | null>(null);
  const publisher = useRef<ReturnType<typeof mountPanePublisher> | null>(null);

  useEffect(() => {
    if (!enabled || !windowId || !owner?.active) return;
    const pane = mountPanePublisher(owner, windowId, (viewport, sequence) => {
      const action: ShellInputActionV1 = {
        controllerId, action: CANVAS_VIEWPORT_ACTION, args: { viewport, sequence },
        provenance: { windowId, causedBy: null, origin: "tick" },
      };
      return onAction(action, { awaitCompletion: true, isCurrent: () => owner.active, started: () => {} });
    });
    publisher.current = pane;
    if (measured.current?.windowId === windowId) pane.offer(measured.current.value);
    return () => { pane.close(); publisher.current = null; };
  }, [enabled, windowId, owner, controllerId, onAction]);

  return useCallback(({ width: cssWidth, height: cssHeight, dpr }: WasmCanvasViewport) => {
    if (!windowId || cssWidth < 0 || cssHeight < 0 || !(dpr > 0)
      || !Number.isFinite(cssWidth * dpr) || !Number.isFinite(cssHeight * dpr)) return;
    const value = cssWidth === 0 || cssHeight === 0 ? null : { cssWidth, cssHeight, dpr };
    measured.current = { windowId, value };
    publisher.current?.offer(value);
  }, [windowId]);
}
