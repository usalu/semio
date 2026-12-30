/** 🪟️ A document cover pauses only its own editor, so keys given in the chrome around it go their way, and restores focus only while it owns it. */
import { useLayoutEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { shellOwnsInputV1 } from "@semio-tech/ui-react";
import { returnsFocusV1 } from "../../🏛️ShellHost/🔀️document-switch/🟦️.ts";

const covered = new WeakMap<HTMLElement, number>();

function pauseSiblings(layer: HTMLElement): () => void {
  const elements = Array.from(layer.parentElement?.children ?? []).filter((node): node is HTMLElement =>
    node instanceof HTMLElement && node !== layer && (!node.inert || covered.has(node)) && !node.hasAttribute("data-editor-cover"));
  for (const element of elements) {
    covered.set(element, (covered.get(element) ?? 0) + 1);
    element.inert = true;
  }
  return () => {
    for (const element of elements) {
      const remaining = (covered.get(element) ?? 1) - 1;
      if (remaining > 0) covered.set(element, remaining);
      else {
        covered.delete(element);
        element.inert = false;
      }
    }
  };
}

export function useEditorCoverV1(ref: { readonly current: HTMLElement | null }, active: boolean, cancel?: () => void, keys?: (event: KeyboardEvent) => "pass" | "swallow"): void {
  const stop = useRef(cancel), asked = useRef(keys);
  stop.current = cancel;
  asked.current = keys;
  useLayoutEffect(() => {
    const layer = ref.current;
    if (!active || !layer) return;
    const page = layer.ownerDocument;
    const view = page.defaultView;
    const shell = layer.closest<HTMLElement>("[data-shell-id]");
    const root = shell ?? layer.parentElement;
    const owns = (target: EventTarget | null) => shellOwnsInputV1(root, target) || (!shell && target === page.body && root === page.body);
    const previous = page.activeElement instanceof HTMLElement && owns(page.activeElement) ? page.activeElement : null;
    const resume = pauseSiblings(layer);
    const block = (event: KeyboardEvent) => {
      if (!owns(event.target) || event.key === "Tab" || event.key === "F5") return;
      if (event.target instanceof Element && event.target !== page.body && !layer.parentElement?.contains(event.target)) return;
      const escape = event.key === "Escape" && stop.current;
      if (!escape && event.target instanceof Node && layer.contains(event.target) && event.target !== layer) {
        if (event.key === "Enter" || event.key === " " || !stop.current) return;
      }
      if (!escape && asked.current?.(event) === "pass") return;
      event.preventDefault();
      event.stopImmediatePropagation();
      if (escape) escape();
    };
    view?.addEventListener("keydown", block, true);
    if (previous || owns(page.body)) (layer.querySelector<HTMLElement>("button:not(:disabled)") ?? layer).focus();
    return () => {
      view?.removeEventListener("keydown", block, true);
      resume();
      if (previous?.isConnected && returnsFocusV1(page.activeElement, page.body, layer)) previous.focus();
    };
  }, [ref, active]);
}
