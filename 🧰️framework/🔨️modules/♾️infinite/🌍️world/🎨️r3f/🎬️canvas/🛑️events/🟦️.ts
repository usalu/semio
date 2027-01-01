/** 🛑️ Gates scene input at the world canvas event source. */
import { sceneHostPort } from "@semio-tech/ui-react";

const INPUT_EVENTS = ["onClick", "onDoubleClick", "onContextMenu", "onPointerDown", "onPointerUp", "onPointerMove", "onWheel"] as const;

export type WorldCanvasActorEventV1 = typeof INPUT_EVENTS[number];
export type WorldCanvasActorGateV1 = Readonly<{
  allow: (name: WorldCanvasActorEventV1, event: Event) => boolean;
  deliverSceneInput?: (name: WorldCanvasActorEventV1, event: Event, handle: () => void) => void;
  acceptSceneHits?: () => boolean;
}>;

/** 🚦️ Leaves event connections and capture cleanup with the host while the actor admits scene input. */
export function worldCanvasActorEventsV1(gate: WorldCanvasActorGateV1): typeof sceneHostPort.fiber.events {
  return store => {
    const manager = sceneHostPort.fiber.events(store);
    if (!manager.handlers) return manager;
    const handlers = { ...manager.handlers };
    for (const name of INPUT_EVENTS) {
      const handle = handlers[name];
      if (handle) handlers[name] = event => {
        if (gate.deliverSceneInput) gate.deliverSceneInput(name, event, () => handle(event));
        else if (gate.allow(name, event)) handle(event);
      };
    }
    return {
      ...manager,
      handlers,
      filter: (hits, state) => gate.acceptSceneHits?.() === false ? [] : manager.filter?.(hits, state) ?? hits,
    };
  };
}
