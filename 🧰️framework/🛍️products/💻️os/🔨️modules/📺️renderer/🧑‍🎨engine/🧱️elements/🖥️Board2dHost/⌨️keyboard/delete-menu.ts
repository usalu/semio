import type { ContextMenuItemSpec } from "@semio-tech/framework";

/** 🗑️ Finds the single enabled leaf the guest assigned to keyboard deletion. */
export function boardDeleteMenuAction(items: readonly ContextMenuItemSpec[]): ContextMenuItemSpec | undefined {
  const commands = items.filter(item => item.intent === "delete" && !item.disabled && !item.separator && !item.children?.length && item.action?.trim());
  return commands.length === 1 ? commands[0] : undefined;
}
