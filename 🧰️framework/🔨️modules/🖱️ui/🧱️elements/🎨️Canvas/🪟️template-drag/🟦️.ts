import type { WindowConfig } from "../../🪟️Window/🟦️.tsx";
import type { UiLabel } from "../../🎗️UiLabel/🟦️.tsx";
import type { IconName } from "@semio-tech/assets";
import * as React from "react";
import type { TreeDragAndDropController } from "../../🌳️Tree/🧲️drag-drop/🟦️.tsx";

/** 🪟️ Window descriptor rendered inside {@link Mode}. */
export interface ModeWindowDescriptor extends Omit<WindowConfig, "children" | "onOpenInNewWindow" | "onMaximize" | "onMinimize" | "onClose"> {
  title?: UiLabel;
  iconId: IconName;
  children: React.ReactNode;
  tabDataAttributes?: Readonly<Record<`data-${string}`, string>>;
}

export const COMPOSE_WINDOW_TEMPLATE_MIME = "application/x-compose-window-template";

/** 👻️ Ephemeral window id used while previewing an external template drag on {@link Mode}. */
export const MODE_TEMPLATE_PREVIEW_WINDOW_ID = "__compose-mode-template-preview__";

export interface WindowTemplateDragSession {
  readonly payload: WindowTemplateDropPayload;
  readonly pointerId?: number;
  readonly label: string;
}

const transfers = new WeakMap<object, WindowTemplateDragSession>();
const releaseListeners = new WeakMap<object, Set<() => void>>();

/** 🧹 Clear a preview when its source finishes or disappears. */
export function onWindowTemplateDragEnd(owner: object, listener: () => void): () => void {
  const listeners = releaseListeners.get(owner) ?? new Set<() => void>();
  releaseListeners.set(owner, listeners);
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** 🪟️ Record the drag in its shell and return a cancellation specific to this source. */
export function beginWindowTemplateDrag(session: WindowTemplateDragSession, owner: object): () => void {
  endWindowTemplateDrag(owner);
  transfers.set(owner, session);
  return () => {
    if (transfers.get(owner) === session) endWindowTemplateDrag(owner);
  };
}

/** ⏹️ Retire the transfer before publishing a drop. */
export function endWindowTemplateDrag(owner: object): void {
  if (transfers.delete(owner)) releaseListeners.get(owner)?.forEach(listener => listener());
}

/** 📖️ Read the current palette template in one shell. */
export function readActiveWindowTemplateDragSession(owner: object): WindowTemplateDragSession | null {
  return transfers.get(owner) ?? null;
}

/** 🌳️ {@link TreeDragAndDropController} for Display rows that carry window-template `dragData`. */
export function windowTemplatePaletteTreeDragController(owner: object): TreeDragAndDropController {
  let pointerId: number | undefined;
  let cancel: (() => void) | undefined;
  const finish = () => {
    pointerId = undefined;
    cancel?.();
    cancel = undefined;
  };
  const readEncoded = (dragData: Record<string, string> | undefined): string | undefined => {
    const payload = dragData?.[COMPOSE_WINDOW_TEMPLATE_MIME];
    return payload?.trim() ? payload : undefined;
  };
  return {
    pointerPaletteDrag: {
      readEncodedDragPayload: readEncoded,
      begin: (_encoded, _types, id) => { pointerId = id; },
      cancel: finish,
    },
    onDragStart: ({ sourceItem }) => {
      const encoded = readEncoded(sourceItem.dragData);
      if (!encoded) {
        return;
      }
      try {
        const payload = JSON.parse(encoded) as WindowTemplateDropPayload;
        if (typeof payload.windowKindId !== "string") {
          return;
        }
        const label = typeof sourceItem.label === "string" ? sourceItem.label : typeof sourceItem.label === "number" ? String(sourceItem.label) : "Window";
        cancel = beginWindowTemplateDrag({ payload, label, pointerId }, owner);
      } catch {}
    },
    onDragEnd: finish,
  };
}

export interface WindowTemplateDropPayload {
  readonly windowKindId: string;
  readonly templateId?: string;
  readonly ownerKey?: string;
}
