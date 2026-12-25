/** 👀️ Brings the form of a command that was just opened into view. The form stands at the end of a long command list, so without this its last fields and "Execute" stay below the edge of the panel. The list renders after the
 * command is marked open, so the form is looked for on the next frames, and the wait ends with the returned function. */
export function revealCommandFormV1(root: ParentNode, frames = 10): () => void {
  let handle = 0;
  const look = (left: number): void => {
    const execute = root.querySelector<HTMLElement>('[id^="command-"][id$="-execute"]');
    if (execute) execute.scrollIntoView({ block: "nearest" });
    else if (left > 0) handle = requestAnimationFrame(() => look(left - 1));
  };
  handle = requestAnimationFrame(() => look(frames));
  return () => cancelAnimationFrame(handle);
}
