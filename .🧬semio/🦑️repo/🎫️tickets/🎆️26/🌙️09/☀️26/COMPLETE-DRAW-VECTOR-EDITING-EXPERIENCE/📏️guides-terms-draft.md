# 📏️ Guide terms (EN, DE) to add in phase B

## `E/🗣️terminology/🦀️.rs` — insert after the `show_rulers:` line

```rust
        ruler_guides: native_en "Ruler Guides", native_de "Lineal-Hilfslinien", reuse_en "Ruler Guides", reuse_de "Lineal-Hilfslinien";
        vertical_guide: native_en "Vertical guide at {position}", native_de "Vertikale Hilfslinie bei {position}", reuse_en "Vertical guide at {position}", reuse_de "Vertikale Hilfslinie bei {position}";
        horizontal_guide: native_en "Horizontal guide at {position}", native_de "Horizontale Hilfslinie bei {position}", reuse_en "Horizontal guide at {position}", reuse_de "Horizontale Hilfslinie bei {position}";
        add_vertical_guide: native_en "Add Vertical Guide", native_de "Vertikale Hilfslinie hinzufügen", reuse_en "Add Vertical Guide", reuse_de "Vertikale Hilfslinie hinzufügen";
        add_horizontal_guide: native_en "Add Horizontal Guide", native_de "Horizontale Hilfslinie hinzufügen", reuse_en "Add Horizontal Guide", reuse_de "Horizontale Hilfslinie hinzufügen";
        lock_guide: native_en "Lock Guide", native_de "Hilfslinie sperren", reuse_en "Lock Guide", reuse_de "Hilfslinie sperren";
        unlock_guide: native_en "Unlock Guide", native_de "Hilfslinie entsperren", reuse_en "Unlock Guide", reuse_de "Hilfslinie entsperren";
        delete_guide: native_en "Delete Guide", native_de "Hilfslinie löschen", reuse_en "Delete Guide", reuse_de "Hilfslinie löschen";
        clear_guides: native_en "Clear Guides", native_de "Alle Hilfslinien entfernen", reuse_en "Clear Guides", reuse_de "Alle Hilfslinien entfernen";
        show_guides: native_en "Show Guides", native_de "Hilfslinien anzeigen", reuse_en "Show Guides", reuse_de "Hilfslinien anzeigen";
        lock_guides: native_en "Lock All Guides", native_de "Alle Hilfslinien sperren", reuse_en "Lock All Guides", reuse_de "Alle Hilfslinien sperren";
        guide_position: native_en "Guide Position", native_de "Position der Hilfslinie", reuse_en "Guide Position", reuse_de "Position der Hilfslinie";
```

## `S/🧬️schema/📢️fault-notices/🦀️.rs` — insert just before the `drawing.internal.invariant` row

```rust
            ("drawing.guide.missing", LocalizedLabel::native("This guide no longer exists.", "Diese Hilfslinie gibt es nicht mehr.")),
            ("drawing.guide.locked", LocalizedLabel::native("The guide is locked. Unlock it first.", "Die Hilfslinie ist gesperrt. Entsperre sie zuerst.")),
            ("drawing.guide.all-locked", LocalizedLabel::native("Every guide is locked. Unlock a guide first.", "Alle Hilfslinien sind gesperrt. Entsperre zuerst eine Hilfslinie.")),
            ("drawing.guide.position", LocalizedLabel::native("The guide position must lie between -10000000 and 10000000.", "Die Position der Hilfslinie muss zwischen -10000000 und 10000000 liegen.")),
            ("drawing.guide.invalid", LocalizedLabel::native("This guide direction is not valid. Choose vertical or horizontal.", "Diese Richtung der Hilfslinie ist ungültig. Wähle vertikal oder horizontal.")),
            ("drawing.guide.too-many", LocalizedLabel::native("The drawing already has 1024 guides. Delete one first.", "Die Zeichnung hat bereits 1024 Hilfslinien. Lösche zuerst eine.")),
```
