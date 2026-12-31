import { elementIdSelector } from "@semio-tech/ui-react";
import { shellElementsV1 } from "../../⌨️window-scope/dom.ts";
import { commandFormElementIdsV1 } from "../../../🛠️ShellHelpers/🎛️command-registry/🆔️form-elements/🟦️.ts";

/** 👀️ Waits for the selected command form in its shell, then reveals Execute and focuses the first field when focus is free. */
export function revealCommandFormV1(root: HTMLElement, commandKey: string, frames = 10): () => void {
  const document = root.ownerDocument;
  const view = document.defaultView;
  if (!view) return () => {};
  const { executeId, argumentPrefix } = commandFormElementIdsV1(commandKey);
  let handle = 0;
  const look = (left: number): void => {
    const execute = shellElementsV1<HTMLElement>(root, elementIdSelector(executeId))[0];
    if (execute) {
      execute.scrollIntoView({ block: "nearest" });
      const held = document.activeElement;
      if (held !== null && held !== document.body) return;
      const fields = shellElementsV1<HTMLElement>(root, "input,textarea,select,button");
      fields.filter(element => element.id.startsWith(argumentPrefix) && !element.matches(":disabled,[hidden]"))
        .sort((above, below) => above.getBoundingClientRect().top - below.getBoundingClientRect().top)[0]?.focus();
    } else if (left > 0) handle = view.requestAnimationFrame(() => look(left - 1));
  };
  handle = view.requestAnimationFrame(() => look(frames));
  return () => view.cancelAnimationFrame(handle);
}
