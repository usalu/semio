# Shooting UI improvements (2026-12-28)

- Sheet size (inspector `sheetSize`, A0–A4, Letter, Tabloid, both ways) is derived from width, height and resolution; nothing new is persisted. `addShot` takes `sheet`; the Catalogue offers an A4 landscape SVG.
- Framed shots (`autoFit`, else Center Model) hide position, target and zoom: the fitted pose exists only in the renderer. A field-of-view edit keeps the framing.
- Menus: `📋️manifest` `offer_verbs` takes argument-only verbs out and files the rest under Camera, Shots, Models, Style, Section; exports stay in File. A new verb is offered with default icon and section until listed there.
- Window "Icon" is "Drawing"; internal id `shooting-icon` unchanged.

Unverified: no Rust compiled or run; no browser check. `🌎️hub/🧩️compositions/🎥️shooting/🧩️component` still carries the old names until regenerated.
