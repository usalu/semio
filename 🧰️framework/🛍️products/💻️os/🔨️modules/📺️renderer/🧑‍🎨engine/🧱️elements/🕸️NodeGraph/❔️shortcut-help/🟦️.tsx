/** ❔️ The shortcut overview of the flow canvas: one declared list ({@link ./🔣️.json}, shape {@link ./🧬️schema/🔣️.json}) drawn as a button and a grouped dialog.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { keybindingPlatformUsesMetaV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { Collapsible, CollapsibleContent, CollapsibleTrigger, SharedBorderRow, Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@semio-tech/ui-react";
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

const KEY_CLASS = "bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground";

const stop = (event: React.SyntheticEvent): void => event.stopPropagation();

/** ❔️ The button that opens the overview, and the dialog; presses and keys on either stay off the graph below. */
export function GraphShortcutHelp({ open, onOpenChange, language, apple = keybindingPlatformUsesMetaV1() }: Readonly<{ open: boolean; onOpenChange: (open: boolean) => void; language: string; apple?: boolean }>) {
  const headingId = React.useId();
  const text = (key: keyof typeof SHORTCUTS.text): string => catalogueText(SHORTCUTS.text[key], language);
  return (
    <div className="contents" onPointerDown={stop} onPointerUp={stop} onDoubleClick={stop} onContextMenu={stop} onDragOver={stop} onDrop={stop} onWheel={stop} onKeyDown={(event) => { if (open || event.key === "Enter" || event.key === " ") event.stopPropagation(); }}>
      <button type="button" data-shared-border-cell="" data-graph-shortcut-help="" aria-haspopup="dialog" aria-expanded={open} aria-keyshortcuts="?" aria-label={text("open")} title={text("open")} className="flex min-h-11 min-w-11 flex-auto items-center justify-center text-sm text-foreground" onClick={() => onOpenChange(true)}>
        <span aria-hidden="true">?</span>
      </button>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent className="grid-rows-[auto_minmax(0,1fr)] overflow-auto">
          <DialogHeader>
            <DialogTitle>{text("title")}</DialogTitle>
            <DialogDescription>{text("description")}</DialogDescription>
          </DialogHeader>
          <div data-graph-shortcuts="" className="min-h-0 min-w-0 overflow-auto overscroll-contain">
            {GRAPH_SHORTCUT_GROUPS.map((group) => (
              <section key={group.id} aria-labelledby={`${headingId}-${group.id}`}>
                <Collapsible defaultOpen>
                  <h3 id={`${headingId}-${group.id}`} className="m-0">
                    <CollapsibleTrigger data-shared-border-cell="" className="flex min-h-11 w-full items-center justify-between bg-muted px-2 text-start text-sm font-semibold [overflow-wrap:anywhere] after:content-['−'] aria-[expanded=false]:after:content-['+']">
                      {catalogueText(group.title, language)}
                    </CollapsibleTrigger>
                  </h3>
                  <CollapsibleContent>
                    <dl className="m-0 text-sm">
                      {group.rows.map((row) => (
                        <SharedBorderRow key={row.id} framed={false} wrap data-graph-shortcut={row.id}>
                          <dt data-shared-border-cell="" className="flex min-w-0 flex-[1_1_10rem] items-center px-2 py-1 [overflow-wrap:anywhere]">{catalogueText(row.label, language)}</dt>
                          <dd data-shared-border-cell="" className="m-0 flex min-w-0 flex-[1_1_10rem] flex-wrap items-center justify-end px-2 py-1 [overflow-wrap:anywhere]">
                            {row.chords.map((chord, index) => (
                              <React.Fragment key={index}>
                                {index > 0 && <span className="px-1 text-muted-foreground">{text("or")}</span>}
                                <span>
                                  {graphChordNames(chord, language, apple).map((name, part) => (
                                    <React.Fragment key={part}>
                                      {part > 0 && "+"}
                                      <kbd className={KEY_CLASS}>{name}</kbd>
                                    </React.Fragment>
                                  ))}
                                </span>
                              </React.Fragment>
                            ))}
                          </dd>
                        </SharedBorderRow>
                      ))}
                    </dl>
                  </CollapsibleContent>
                </Collapsible>
              </section>
            ))}
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}
