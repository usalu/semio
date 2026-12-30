/** 🔢️ The typed twin of a colour control: a hex field that takes what people paste and hands on the one spelling programs read. */
import * as React from "react";
import { Input, useLabel } from "@semio-tech/ui-react";

/** 🔢️ `#rrggbb` for three or six hex digits, with or without `#`, in either case and with spaces around; `null` for anything else. An alpha pair is refused: opacity has its own field. */
export function hexColourV1(typed: string): string | null {
  const digits = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(typed.trim())?.[1]?.toLowerCase();
  return digits === undefined ? null : `#${digits.length === 3 ? [...digits].map((digit) => digit + digit).join("") : digits}`;
}

/** 🔢️ Named after its field like the swatch beside it, plus what it takes. Enter and leaving commit, Escape restores, and a text that is no hex colour keeps the stored colour and says why. */
export function HexColourField({ id, value, label, labelledBy, disabled, onCommit }: { readonly id: string; readonly value: string; readonly label: string | undefined; readonly labelledBy: string | undefined; readonly disabled: boolean; readonly onCommit: (colour: string) => void }) {
  const [draft, setDraft] = React.useState<string | null>(null);
  const [refused, setRefused] = React.useState(false);
  const name = useLabel("ui.host.colourHex");
  const reason = useLabel("ui.host.colourHexRefused");
  const commit = () => {
    if (draft === null) return;
    const colour = hexColourV1(draft);
    if (colour === null) { setRefused(true); return; }
    setDraft(null);
    setRefused(false);
    if (colour !== value) onCommit(colour);
  };
  return (<>
    <Input id={id} type="text" spellCheck={false} autoComplete="off" disabled={disabled} aria-label={label ? `${label}: ${name}` : name} aria-labelledby={labelledBy ? `${labelledBy} ${id}-name` : undefined} data-draft-dirty={draft === null ? undefined : "true"} aria-invalid={refused || undefined} aria-describedby={refused ? `${id}-refusal` : undefined}
      className="min-h-[var(--tree-inline-control-height,var(--size-medium))] w-full min-w-0 font-mono" value={draft ?? value}
      onChange={(event) => { setDraft(event.target.value); setRefused(false); }}
      onKeyDown={(event) => {
        if (event.key === "Enter") { event.preventDefault(); commit(); }
        else if (event.key === "Escape" && draft !== null) { event.preventDefault(); event.stopPropagation(); setDraft(null); setRefused(false); }
      }}
      onBlur={commit} />
    {labelledBy ? <span id={`${id}-name`} className="sr-only">{name}</span> : null}
    {refused ? <span id={`${id}-refusal`} role="alert" className="text-destructive block w-full text-xs leading-tight">{reason}</span> : null}
  </>);
}
