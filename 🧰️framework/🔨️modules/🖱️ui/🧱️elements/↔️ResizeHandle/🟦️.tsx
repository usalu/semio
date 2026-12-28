import * as React from "react";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { useControlAccessibleLabel } from "../🏷️Label/🟦️.tsx";
import { usePointerDrag } from "../../🔨️modules/🫳️pointer-drag/🟦️.tsx";

interface ResizeProps {
  readonly kind: "panel" | "pane";
  readonly horizontal: "left" | "middle" | "right";
  readonly controlId?: string;
  readonly label?: string;
  readonly size: number;
  readonly minSize: number;
  readonly maxSize: number;
  readonly onSizeChange: (size: number) => void;
  readonly onActiveChange?: (active: boolean) => void;
}

/** ↔️ The free edge moves with the pointer. Centered surfaces move both edges together. */
function ResizeHandle({ kind, horizontal, side, controlId, label, size, minSize, maxSize, onSizeChange, onActiveChange }: ResizeProps & { readonly side: "left" | "right" }) {
  const name = useControlAccessibleLabel(controlId, label);
  const start = reactHostPort.useRef<{ x: number; size: number } | null>(null);
  const factor = (side === "right" ? 1 : -1) * (horizontal === "middle" ? 2 : 1);
  const min = Math.min(minSize, maxSize);
  const clamp = (value: number) => Math.min(maxSize, Math.max(min, value));
  const finish = () => {
    start.current = null;
    onActiveChange?.(false);
  };
  const pointer = usePointerDrag<HTMLDivElement>({
    onStart: (event) => {
      event.preventDefault();
      start.current = { x: event.clientX, size };
      onActiveChange?.(true);
    },
    onMove: (event) => {
      if (start.current) onSizeChange(clamp(start.current.size + factor * (event.clientX - start.current.x)));
    },
    onEnd: finish,
    onCancel: finish,
  });
  const onKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (event.altKey || event.metaKey || event.ctrlKey) return;
    const step = factor * (event.shiftKey ? 10 : 1);
    const next = event.key === "Home" ? min : event.key === "End" ? maxSize :
      event.key === "ArrowLeft" ? size - step : event.key === "ArrowRight" ? size + step : undefined;
    if (next === undefined) return;
    event.preventDefault();
    event.stopPropagation();
    onSizeChange(clamp(next));
  };
  return <div data-slot={kind === "panel" ? "panel-resize-handle" : "pane-resize-handle"}
    role="separator" aria-orientation="vertical" aria-label={name} aria-valuemin={min} aria-valuemax={maxSize} aria-valuenow={clamp(size)}
    tabIndex={0} onKeyDown={onKeyDown} {...pointer}
    className={`absolute top-0 bottom-0 z-20 ${side === "left" ? "left-0" : "right-0"} w-single max-w-1/2 cursor-ew-resize touch-none focus-visible:bg-active-base`} />;
}

/** 📐️ A side panel has one inner handle. A centered panel has two. */
export function ResizeHandles(props: ResizeProps) {
  return <>
    {props.horizontal !== "left" && <ResizeHandle {...props} side="left" />}
    {props.horizontal !== "right" && <ResizeHandle {...props} side="right" />}
  </>;
}
