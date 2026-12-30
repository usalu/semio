/** ⌨️ The unmodified menu key or Shift+F10 opens the focused editor menu once. */
export function editorMenuKey(event: Readonly<{ key: string; shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean; isComposing?: boolean; repeat?: boolean; defaultPrevented?: boolean; nativeEvent?: { readonly isComposing?: boolean } }>): boolean {
  return !event.defaultPrevented && !event.isComposing && !event.nativeEvent?.isComposing && !event.repeat && !event.ctrlKey && !event.metaKey && !event.altKey &&
    (event.key === "ContextMenu" ? !event.shiftKey : event.key === "F10" && event.shiftKey === true);
}

/** 🎯️ The focused target’s center anchors a keyboard-opened context menu. */
export function editorMenuAnchor(target: Element): { x: number; y: number } {
  const rect = target.getBoundingClientRect();
  return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 };
}
