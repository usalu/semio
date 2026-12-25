/** ❔️ The shortcut overview of the flow canvas: one declared list ({@link ./🔣️.json}, shape {@link ./🧬️schema/🔣️.json}) drawn as a button and a grouped dialog.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { keybindingPlatformUsesMetaV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { catalogueText } from "../🧩️extension-texts/🟦️.ts";
import SHORTCUTS from "./🔣️.json";

type Text = { readonly en: string; readonly de: string };

export const GRAPH_SHORTCUT_GROUPS = SHORTCUTS.groups;

/** 🏷️ The names of the keys of one chord on this platform, in the language of the interface. */
export function graphChordNames(chord: readonly string[], language: string, apple: boolean): string[] {
  return chord.map((token) => {
    const name = (SHORTCUTS.names as Readonly<Record<string, Text | { readonly apple: Text; readonly other: Text }>>)[token];
    if (!name) return token.toUpperCase();
    return catalogueText("en" in name ? name : apple ? name.apple : name.other, language);
  });
}

const KEY_CLASS = "rounded border border-border bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground";

const stop = (event: React.SyntheticEvent): void => event.stopPropagation();

/** ❔️ The button that opens the overview, and the dialog; presses and keys on either stay off the graph below. */
export function GraphShortcutHelp({ open, onOpenChange, language, apple = keybindingPlatformUsesMetaV1() }: Readonly<{ open: boolean; onOpenChange: (open: boolean) => void; language: string; apple?: boolean }>) {
  const headingId = React.useId();
  const text = (key: keyof typeof SHORTCUTS.text): string => catalogueText(SHORTCUTS.text[key], language);
  return (
    <div className="contents" onPointerDown={stop} onPointerUp={stop} onDoubleClick={stop} onContextMenu={stop} onDragOver={stop} onDrop={stop} onWheel={stop} onKeyDown={(event) => { if (open || event.key === "Enter" || event.key === " ") event.stopPropagation(); }}>
      <button type="button" data-graph-shortcut-help="" aria-haspopup="dialog" aria-expanded={open} aria-keyshortcuts="?" aria-label={text("open")} title={text("open")} className="absolute bottom-2 left-2 z-30 flex min-h-11 min-w-11 items-center justify-center rounded border border-border bg-background text-sm text-foreground" onClick={() => onOpenChange(true)}>
        <span aria-hidden="true">?</span>
      </button>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{text("title")}</DialogTitle>
            <DialogDescription>{text("description")}</DialogDescription>
          </DialogHeader>
          <div className="flex flex-col gap-4 px-4 pb-4">
            {GRAPH_SHORTCUT_GROUPS.map((group) => (
              <section key={group.id} aria-labelledby={`${headingId}-${group.id}`}>
                <h3 id={`${headingId}-${group.id}`} className="mb-1 text-sm font-semibold">{catalogueText(group.title, language)}</h3>
                <dl className="m-0 flex flex-col gap-1 text-sm">
                  {group.rows.map((row) => (
                    <div key={row.id} data-graph-shortcut={row.id} className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                      <dt>{catalogueText(row.label, language)}</dt>
                      <dd className="m-0 flex flex-wrap items-baseline gap-1">
                        {row.chords.map((chord, index) => (
                          <React.Fragment key={chord.join(" ")}>
                            {index > 0 && <span className="text-muted-foreground">{text("or")}</span>}
                            <span>
                              {graphChordNames(chord, language, apple).map((name, part) => (
                                <React.Fragment key={name}>
                                  {part > 0 && "+"}
                                  <kbd className={KEY_CLASS}>{name}</kbd>
                                </React.Fragment>
                              ))}
                            </span>
                          </React.Fragment>
                        ))}
                      </dd>
                    </div>
                  ))}
                </dl>
              </section>
            ))}
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}
