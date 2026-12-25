# ⌨️ Raster shortcut overview, EN and DE

The overview (shift+?) is generated from the manifest (`app_shortcut_rows`): a row's text is the tool, utility or command label. There is no hand-written list, so there is no patch: this is the expected content after the pen and view-rotation patches are merged.

## Tools
| Key | English | Deutsch | Source |
| --- | --- | --- | --- |
| Shift+V | Select Layers | Ebenen auswählen | r6 tool table |
| V | Move | Verschieben | r6 tool table |
| Shift+T | Free Transform | Frei transformieren | r6 tool table |
| C | Crop | Zuschneiden | r6 tool table |
| M | Marquee Select | Rahmenauswahl | r6 tool table |
| Shift+M | Ellipse Select | Ellipsenauswahl | r6 tool table |
| L | Lasso Select | Lassoauswahl | r6 tool table |
| P | Pen | Zeichenstift | **pen patch, not in r6**; bind `p`, not `shift+p` |
| W | Wand Select | Zauberstabauswahl | r6 tool table |
| B | Brush | Pinsel | r6 tool table |
| Shift+B | Pencil | Bleistift | r6 tool table |
| E | Eraser | Radiergummi | r6 tool table |
| Shift+E | Magic Eraser | Magischer Radierer | r6 tool table |
| G | Bucket | Farbeimer | r6 tool table |
| Shift+G | Gradient | Verlauf | r6 tool table |
| S | Clone Stamp | Kopierstempel | r6 tool table |
| J | Healing Brush | Reparaturpinsel | r6 tool table |
| Shift+R | Smudge | Verwischen | r6 tool table |
| O | Dodge | Abwedeln | r6 tool table |
| Shift+O | Burn | Nachbelichten | r6 tool table |
| I | Sample Color | Farbe aufnehmen | r6 tool table |
| T | Text | Text | r6 tool table |
| U | Shape | Form | r6 tool table |
| Z | Zoom | Zoom | r6 tool table |
| H | Pan | Verschieben | r6 utility |

## Quick mask
| Key | English | Deutsch | Source |
| --- | --- | --- | --- |
| Q | Quick mask on or off | Schnellmaske ein oder aus | r6 binding; overview label see below |
| Delete, Backspace | Delete (in quick mask: clear the mask) | Löschen (in der Schnellmaske: Maske leeren) | r6 |

## Canvas keys
| Key | English | Deutsch | Source |
| --- | --- | --- | --- |
| R | Rotate view (hold) | Ansicht drehen (halten) | **view-rotation patch, not in r6**; canvas key, no overview row |
| Space | Pan (hold) | Verschieben (halten) | canvas key, no overview row |

## Editing, view, application
| Key | English | Deutsch | Source |
| --- | --- | --- | --- |
| Ctrl/⌘+J | Duplicate Selected Layer | Ausgewählte Ebene duplizieren | r6 |
| Ctrl/⌘+A | Select All Pixels | Alle Pixel auswählen | r6 |
| Shift+A | Select Opaque Pixels | Deckende Pixel auswählen | r6 |
| Shift+S | Drop Shadow | Schlagschatten | r6 |
| Shift+K | Outline | Kontur | r6 |
| Ctrl/⌘+D | Deselect Pixels | Pixelauswahl aufheben | r6 |
| Ctrl/⌘+Shift+I | Invert Pixel Selection | Pixelauswahl umkehren | r6 |
| ] | Larger Brush | Pinsel vergrößern | r6 |
| [ | Smaller Brush | Pinsel verkleinern | r6 |
| X | Swap Colors | Farben tauschen | r6 |
| Ctrl/⌘+G | Group Layers | Ebenen gruppieren | r6 |
| Ctrl/⌘+Shift+G | Ungroup Layers | Gruppierung aufheben | r6 |
| Ctrl/⌘+Shift+↑ | Move Layers Up | Ebenen nach oben | r6 |
| Ctrl/⌘+Shift+↓ | Move Layers Down | Ebenen nach unten | r6 |
| Ctrl/⌘+Alt+↑ | Layers to Top | Ebenen ganz nach oben | r6 |
| Ctrl/⌘+Alt+↓ | Layers to Bottom | Ebenen ganz nach unten | r6 |
| Alt+↑ | Select Layer Above | Ebene darüber auswählen | r6 |
| Alt+↓ | Select Layer Below | Ebene darunter auswählen | r6 |
| Alt+Shift+↑ | Extend Selection Up | Auswahl nach oben erweitern | r6 |
| Alt+Shift+↓ | Extend Selection Down | Auswahl nach unten erweitern | r6 |
| Ctrl/⌘+E | Merge Selected Layers | Ausgewählte Ebenen vereinen | r6 |
| Shift+] | Harder Brush | Pinsel härter | r6 |
| Shift+[ | Softer Brush | Pinsel weicher | r6 |
| D | Default Colors | Standardfarben | r6 |
| Ctrl/⌘+= | Zoom In | Vergrößern | r6 |
| Ctrl/⌘+- | Zoom Out | Verkleinern | r6 |
| Shift+0 | Actual Size | Originalgröße | r6 |
| Ctrl/⌘+0, Shift+1 | Fit to Window | In Fenster einpassen | r6 |
| N | Next Brush Preset | Nächste Pinselvorgabe | r6 |
| Shift+N | Previous Brush Preset | Vorherige Pinselvorgabe | r6 |
| Shift+Y | Next symmetry mode | Nächste Symmetrie | r6 binding; overview label see below |
| Shift+F | Fill with the pattern | Mit dem Muster füllen | r6 binding; overview label see below |
| Esc | Discard the filter draft | Filterentwurf verwerfen | r6 binding; overview label see below |
| Ctrl/⌘+Z | Undo | Rückgängig | framework |
| Ctrl/⌘+Shift+Z | Redo | Wiederholen | framework |
| Ctrl/⌘+C | Copy | Kopieren | framework |
| Ctrl/⌘+X | Cut | Ausschneiden | framework |
| Ctrl/⌘+V | Paste | Einfügen | framework |

## Rows whose generated text is wrong today

A binding with arguments is labelled "<command label>: <humanized values>", so these four read badly, with English words in the German overview:

| Key | Shown now (EN) | Wanted EN / DE |
| --- | --- | --- |
| Q | Set Tool Option: Quick Mask, Toggle | Quick mask on or off / Schnellmaske ein oder aus |
| Shift+Y | Set Tool Option: Symmetry, Next | Next symmetry mode / Nächste Symmetrie |
| Shift+F | Fill Selection: ... | Fill with the pattern / Mit dem Muster füllen |
| Esc | Set Filter Parameter: ... | Discard the filter draft / Filterentwurf verwerfen |

(The "shown now" column is derived by reading `argument_label`, not observed in a build.)

Recommended fix (framework, not done): an optional localized label on a keybinding declaration (`KeybindingSpec`, its manifest form and the TypeScript twin of the catalogue). Declaring enum options on `setPaintTool`'s arguments would also name them, but would restrict what agents may send.
