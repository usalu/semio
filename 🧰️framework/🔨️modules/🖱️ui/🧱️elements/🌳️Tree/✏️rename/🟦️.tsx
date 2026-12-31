import * as React from "react";
import { useLabelFormatter } from "../../🏷️Label/🟦️.tsx";
import { registerEscapeKeeperV1 } from "../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";

/** ✏️ The inline name field of a tree row: Enter or leaving it commits, Escape cancels, and no key reaches the tree. */
export function TreeRenameInput({ value, label, onDone }: { readonly value: string; readonly label: string; readonly onDone: (name: string | null, refocus: boolean) => void }) {
  const renameLabel = useLabelFormatter("ui.host.treeRename");
  const field = React.useRef<HTMLInputElement>(null);
  React.useLayoutEffect(() => registerEscapeKeeperV1(event => event.target === field.current), []);
  const [draft, setDraft] = React.useState<string | null>(null);
  const shown = draft ?? value;
  const done = React.useRef(false);
  const finish = (next: string | null, refocus: boolean): void => {
    if (done.current) return;
    done.current = true;
    onDone(next === value ? null : next, refocus);
  };
  return (
    <input
      ref={field}
      autoFocus
      data-slot="tree-rename"
      aria-label={renameLabel({ name: label })}
      placeholder={label}
      value={shown}
      className="w-full min-w-0 border bg-transparent px-single"
      onFocus={(event) => event.target.select()}
      onChange={(event) => setDraft(event.target.value === value ? null : event.target.value)}
      onBlur={() => finish(shown, false)}
      onClick={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
      onPointerDown={(event) => event.stopPropagation()}
      onDragStart={(event) => {
        event.preventDefault();
        event.stopPropagation();
      }}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.nativeEvent.isComposing) return;
        if (event.key === "Enter") {
          event.preventDefault();
          finish(shown, true);
        } else if (event.key === "Escape") {
          event.preventDefault();
          finish(null, true);
        }
      }}
    />
  );
}
