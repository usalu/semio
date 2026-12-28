/** ⚡️ Alternate formats alongside the one-click export. */
import { useEffect, useId, useState, type ReactElement } from "react";
import { ContextActions, targetAnchor, type ContextAction } from "../../🪟️chrome/📋️context/🟦️.tsx";
import { Button } from "../../🪟️chrome/🟦️.tsx";

/** 📥️ A quick export format menu that leaves the detailed export settings intact. */
export function QuickExportMenu({ label, disabled, actions }: { readonly label: string; readonly disabled: boolean; readonly actions: () => readonly ContextAction[] }): ReactElement {
  const id = useId();
  const [trigger, setTrigger] = useState<HTMLButtonElement | null>(null);
  const opened = trigger !== null && !disabled;
  useEffect(() => { if (disabled) setTrigger(null); }, [disabled]);
  return <>
    <Button grouped icon="chevron-down" className="min-h-11 min-w-11 justify-center" title={label} aria-label={label} aria-haspopup="menu" aria-expanded={opened} aria-controls={opened ? id : undefined} disabled={disabled}
      onPointerDown={(event) => { if (opened) event.preventDefault(); }}
      onClick={(event) => setTrigger(opened ? null : event.currentTarget)}
      onKeyDown={(event) => { if (event.key === "ArrowDown") { event.preventDefault(); setTrigger(event.currentTarget); } }} />
    {opened ? <ContextActions id={id} label={label} anchor={targetAnchor(trigger)} trigger={trigger} actions={actions()} close={(restore) => { setTrigger(null); if (restore) trigger.focus(); }} /> : null}
  </>;
}
