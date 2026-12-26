/** 👀️ Brings the form of a command that was just opened into view. The form stands at the end of a long command list, so without this its last fields and "Execute" stay below the edge of the panel. The list renders after the
 * command is marked open, so the form is looked for on the next frames, and the wait ends with the returned function. A command picked from the search leaves the focus nowhere:
 * its first field takes it then, so the form can be filled without the pointer. */
export function revealCommandFormV1(root: ParentNode, frames = 10): () => void {
  let handle = 0;
  const look = (left: number): void => {
    const execute = root.querySelector<HTMLElement>('[id^="command-"][id$="-execute"]');
    if (execute) {
      execute.scrollIntoView({ block: "nearest" });
      const command = execute.id.slice("command-".length, -"-execute".length);
      const field = [...root.querySelectorAll<HTMLElement>("input,textarea,select,button")].filter((element) => element.id.includes(command) && element.id.includes(".arg.")).sort((above, below) => above.getBoundingClientRect().top - below.getBoundingClientRect().top)[0];
      const held = document.activeElement;
      if (field && (held === null || held === document.body)) field.focus();
    } else if (left > 0) handle = requestAnimationFrame(() => look(left - 1));
  };
  handle = requestAnimationFrame(() => look(frames));
  return () => cancelAnimationFrame(handle);
}
