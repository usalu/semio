/** 📌️ The popover of the bars: a button that opens a small non-modal dialog beside it — on a phone a sheet above the footer — and closes it again on Escape (focus returns to the button) and on a press outside. The dialog is drawn at the end of the client, so no band that scrolls or clips can cut it, and placed from the button's own box. The status pill, the language menu and the More menu are made of it.
 *
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/ — the disclosure pattern it follows
 */

import { useEffect, useId, useLayoutEffect, useRef, useState, type CSSProperties, type ReactElement, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { cn } from "@semio-tech/ui-react/chrome";

/** 🔘️ What a popover hands its button: whether it is open, the attributes that tie the button to the dialog, and the function that flips it. */
export interface PopoverButton {
  readonly open: boolean;
  readonly toggle: () => void;
  readonly attributes: { readonly "aria-expanded": boolean; readonly "aria-haspopup": "dialog"; readonly "aria-controls": string | undefined };
}

interface Anchor {
  readonly above: boolean;
  readonly style: CSSProperties;
}

function anchorOf(button: Element, side: "start" | "end"): Anchor {
  const box = button.getBoundingClientRect();
  const view = button.ownerDocument.defaultView!;
  const above = box.top > view.innerHeight / 2;
  return {
    above,
    style: {
      ["--popover-top" as string]: `${box.bottom + 8}px`,
      ["--popover-bottom" as string]: `${view.innerHeight - box.top + 8}px`,
      ...(side === "end" ? { ["--popover-end" as string]: `${Math.max(8, view.innerWidth - box.right)}px` } : { ["--popover-start" as string]: `${Math.max(8, box.left)}px` }),
    } as CSSProperties,
  };
}

/** 📌️ A popover named `label`: `button` draws the opener, `children` the content (a function gets the way to close it); `side` is the end of the button the dialog aligns to. */
export function BarPopover(props: { readonly label: string; readonly side?: "start" | "end"; readonly className?: string; readonly button: (button: PopoverButton) => ReactElement; readonly children: ReactNode | ((close: () => void) => ReactNode) }): ReactElement {
  const { label, side = "end", button, children } = props;
  const [open, setOpen] = useState(false);
  const [anchor, setAnchor] = useState<Anchor | undefined>(undefined);
  const host = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDivElement | null>(null);
  const id = useId();
  const place = (): void => {
    const opener = host.current?.querySelector("[aria-haspopup]");
    if (opener) setAnchor(anchorOf(opener, side));
  };
  useLayoutEffect(() => {
    if (open) place();
    else setAnchor(undefined);
  }, [open]);
  useEffect(() => {
    if (!open) return;
    const inside = (target: EventTarget | null): boolean => target instanceof Node && (host.current?.contains(target) === true || dialog.current?.contains(target) === true);
    const outside = (event: PointerEvent): void => {
      if (!inside(event.target)) setOpen(false);
    };
    const escape = (event: KeyboardEvent): void => {
      if (event.key !== "Escape") return;
      event.stopPropagation();
      setOpen(false);
      host.current?.querySelector<HTMLElement>("[aria-haspopup]")?.focus();
    };
    document.addEventListener("pointerdown", outside, true);
    document.addEventListener("keydown", escape, true);
    window.addEventListener("resize", place);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("keydown", escape, true);
      window.removeEventListener("resize", place);
    };
  }, [open]);
  const close = (): void => setOpen(false);
  const root = host.current?.closest(".course-app") ?? null;
  return (
    <div ref={host} data-course-popover-host="" className={cn("course-popover-host", props.className)}>
      {button({ open, toggle: () => setOpen((was) => !was), attributes: { "aria-expanded": open, "aria-haspopup": "dialog", "aria-controls": open ? id : undefined } })}
      {open && anchor !== undefined && root !== null
        ? createPortal(
            <div ref={dialog} id={id} role="dialog" aria-label={label} data-side={side} data-placement={anchor.above ? "above" : "below"} style={anchor.style} className="course-popover">
              {typeof children === "function" ? children(close) : children}
            </div>,
            root,
          )
        : null}
    </div>
  );
}
