import type { UiTranslationSchema } from "../../🧱️elements/📚️I18n/🟦️.tsx";

/** 🧭️ Shell navigation, search, panel and display chrome labels (`de`). */
export const shellChromeDe = {
  nav: {
    back: {
      label: {
        normal: "Zurück",
        beginner: "Zurück",
      },
    },
    forward: {
      label: {
        normal: "Vorwärts",
        beginner: "Vorwärts",
      },
    },
    up: {
      label: {
        normal: "Eine Ebene hoch",
        beginner: "Eine Ebene hoch",
      },
    },
  },
  search: {
    toggle: {
      label: {
        normal: "Suche",
        beginner: "Suche",
      },
    },
    close: {
      label: {
        normal: "Suche schließen",
        beginner: "Suche schließen",
      },
    },
    title: {
      label: {
        normal: "Suche",
        beginner: "Suche",
      },
    },
    description: {
      label: {
        normal: "Nach Elementen suchen",
        beginner: "Nach Elementen suchen",
      },
    },
    placeholder: {
      label: {
        normal: "Suchen...",
        beginner: "Suchen...",
      },
    },
    empty: {
      label: {
        normal: "Keine Ergebnisse gefunden.",
        beginner: "Keine Ergebnisse gefunden.",
      },
    },
    category: {
      panels: { label: { normal: "Panels", beginner: "Panels" } },
      windows: { label: { normal: "Fenster", beginner: "Fenster" } },
      catalogue: { label: { normal: "Katalog", beginner: "Katalog" } },
      // 🏠️ "Space" here is a deliberate, deferred duplicate of the host plugin's own manifest label
      // (`App::builder(S_PLAY_APP_ID, LocalizedLabel::native("Space", "Space"))`,
      // ✏️s/🔌️plugins/🪐️space/⚙️engine/🪐️space/🦀️.rs:869) — reading it from there via
      // `resolveManifestLabel(hostApp.label, …)` (the same pattern `appWindowLabel` already uses)
      // is the correct fix, EXCEPT `ShellHost/🟦️.tsx`'s `hostApp` lookup (line ~1132,
      // `manifest.apps.find(app => app.id === hostConfig?.hostAppId)`) is ALREADY always
      // `undefined`: `hostConfig.hostAppId` is the raw Cargo.toml `host = { shell = "studio" }`
      // alias, never the real dialect-derived `AppDefinition.id`
      // (`s.space.studio@1/*#editor`) — a pre-existing bug the same file's own w4-h comment
      // (lines 4112-4121) already documents and declines to fix. Wiring this label to
      // `hostApp?.label` today would render an EMPTY category header, not "Space" — a regression.
      // Fix plan (needs a new field, not a string-matching workaround): add
      // `AppDefinition.host_role: Option<HostRole>` (`Landing`/`Host`) in
      // `🧰️framework/🔨️modules/🛂️manifest/🦀️.rs` (~3034), a `.host_role(...)` builder
      // method on `AppBuilder`/forwarded by `EditorBuilder`/`ViewerBuilder`
      // (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`), set it in
      // `create_home_app()`/`create_space_app()`, regenerate the TS mirror, then have
      // `ShellHost/🟦️.tsx:1132-1133` match on `hostRole` instead of the broken id
      // comparison. See
      // `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️29/STUBS-AND-PLACEHOLDERS-COMPLETION/📓️hostapp-label-layering.md`.
      hostApp: { label: { normal: "Space", beginner: "Space" } },
      navigation: { label: { normal: "Navigation", beginner: "Navigation" } },
    },
  },
  palette: {
    undo: { label: { normal: "Rückgängig", beginner: "Rückgängig" } },
    redo: { label: { normal: "Wiederholen", beginner: "Wiederholen" } },
    goHome: { label: { normal: "Nach Hause", beginner: "Nach Hause" } },
    spawnPrefix: { label: { normal: "Erzeugen", beginner: "Erzeugen" } },
  },
  rowControlFocus: {
    refused: { label: { normal: "Diese Zeile lässt sich nicht bearbeiten", beginner: "Diese Zeile lässt sich nicht bearbeiten" } },
  },
  windowFocus: {
    raised: { label: { normal: "Fenster {{name}} fokussiert", beginner: "Fenster {{name}} fokussiert" } },
    opened: { label: { normal: "Fenster {{name}} geöffnet und fokussiert", beginner: "Fenster {{name}} geöffnet und fokussiert" } },
    refused: { label: { normal: "Das Fenster {{name}} kann hier nicht angezeigt werden", beginner: "Das Fenster {{name}} kann hier nicht angezeigt werden" } },
    unavailable: { label: { normal: "Das Fenster {{name}} gehört nicht zum Layout {{device}}", beginner: "Das Fenster {{name}} gehört nicht zum Layout {{device}}" } },
    device: {
      desktop: { label: { normal: "Desktop", beginner: "Desktop" } },
      mobile: { label: { normal: "Mobilgerät", beginner: "Mobilgerät" } },
      tablet: { label: { normal: "Tablet", beginner: "Tablet" } },
    },
  },
  panel: {
    artifact: { label: { normal: "Dokument", beginner: "Dokument" } },
    catalogue: { label: { normal: "Katalog", beginner: "Katalog" } },
    inspection: { label: { normal: "Inspektion", beginner: "Inspektion" } },
    parameters: { label: { normal: "Parameter", beginner: "Parameter" } },
    artifactEmpty: { label: { normal: "—", beginner: "—" } },
    sync: { label: { normal: "Synchronisierung", beginner: "Synchronisierung" } },
    actions: { label: { normal: "Aktionen", beginner: "Aktionen" } },
    history: { label: { normal: "Verlauf", beginner: "Verlauf" } },
  },
  tree: {
    drag: {
      sort: { label: { normal: "Sortieren", beginner: "Zeile sortieren" } },
      sortTarget: { label: { normal: "Linksklick gedrückt halten, um {{target}} zu ziehen", beginner: "Linksklick gedrückt halten, um {{target}} zu ziehen" } },
      transfer: { label: { normal: "Verschieben", beginner: "In ein Fenster ziehen" } },
      transferTarget: { label: { normal: "Linksklick gedrückt halten, um {{target}} zu ziehen", beginner: "Linksklick gedrückt halten, um {{target}} zu ziehen" } },
    },
    tabGroups: { label: { normal: "Gruppen von {{target}}", beginner: "Gruppen von {{target}}" } },
    tabsAll: { label: { normal: "Alle Paneele", beginner: "Alle Paneele" } },
    previousBranch: { label: { normal: "Vorheriger Zweig", beginner: "Vorheriger Zweig" } },
    nextBranch: { label: { normal: "Nächster Zweig", beginner: "Nächster Zweig" } },
    tabsEarlier: { label: { normal: "Frühere Tabs anzeigen", beginner: "Frühere Tabs anzeigen" } },
    tabsLater: { label: { normal: "Weitere Tabs anzeigen", beginner: "Weitere Tabs anzeigen" } },
  },
  find: {
    toggle: {
      label: {
        normal: "Finden",
        beginner: "Im aktuellen Kontext finden",
      },
    },
    title: {
      label: {
        normal: "Finden",
        beginner: "Finden",
      },
    },
    description: {
      label: {
        normal: "Elemente in dieser Ansicht finden",
        beginner: "Elemente in dieser Ansicht finden",
      },
    },
    placeholder: {
      label: {
        normal: "Finden...",
        beginner: "Finden...",
      },
    },
    empty: {
      label: {
        normal: "Keine Ergebnisse gefunden.",
        beginner: "Keine Ergebnisse gefunden.",
      },
    },
  },
  fullscreen: {
    toggle: {
      label: {
        normal: "Vollbild",
        beginner: "Vollbild",
      },
    },
    exit: {
      label: {
        normal: "Vollbild beenden",
        beginner: "Vollbild beenden",
      },
    },
  },
  mobilePanel: {
    toggle: {
      label: {
        normal: "Panel",
        beginner: "Panel",
      },
    },
    app: {
      label: {
        normal: "App",
        beginner: "App",
      },
    },
  },
  panelToggle: {
    topLeft: {
      label: {
        normal: "Oben links",
        beginner: "Oben links",
      },
    },
    topRight: {
      label: {
        normal: "Oben rechts",
        beginner: "Oben rechts",
      },
    },
    bottomLeft: {
      label: {
        normal: "Unten links",
        beginner: "Unten links",
      },
    },
    bottomRight: {
      label: {
        normal: "Unten rechts",
        beginner: "Unten rechts",
      },
    },
    display: {
      label: {
        normal: "Anzeige",
        beginner: "Anzeige",
      },
    },
    command: {
      label: {
        normal: "Befehl",
        beginner: "Befehl",
      },
    },
    tool: {
      label: {
        normal: "Werkzeug",
        beginner: "Werkzeug",
      },
    },
    overview: {
      label: {
        normal: "Übersicht",
        beginner: "Übersicht",
      },
    },
    workbench: {
      label: {
        normal: "Arbeitsbereich",
        beginner: "Arbeitsbereich",
      },
    },
    details: {
      label: {
        normal: "Details",
        beginner: "Details",
      },
    },
    settings: {
      label: {
        normal: "Einstellungen",
        beginner: "Einstellungen",
      },
    },
    chat: {
      label: {
        normal: "Chat",
        beginner: "Chat",
      },
    },
    plugins: {
      label: {
        normal: "Plugins",
        beginner: "Plugins",
      },
    },
    taskManager: {
      label: {
        normal: "Aufgaben",
        beginner: "Aufgaben",
      },
    },
  },
  display: {
    tab: {
      windows: { label: { normal: "Fenster", beginner: "Fenster" } },
      layout: { label: { normal: "Layout", beginner: "Layout" } },
    },
    saveLayout: { label: { normal: "Layout speichern", beginner: "Layout speichern" } },
    saveLayoutPlaceholder: { label: { normal: "Layoutname", beginner: "Layoutname" } },
    saveCurrentLayout: { label: { normal: "Aktuelles Layout speichern", beginner: "Aktuelles Layout speichern" } },
    deleteLayout: { label: { normal: "Löschen", beginner: "Löschen" } },
    emptyShell: {
      label: {
        normal: "Fenster aus Anzeige in der Navigationsleiste hierher ziehen oder ein gespeichertes Layout wiederherstellen.",
        beginner: "Fenster aus Anzeige in der Navigationsleiste hierher ziehen oder ein gespeichertes Layout wiederherstellen.",
      },
    },
    layouts: { label: { normal: "Layouts", beginner: "Layouts" } },
    saved: { label: { normal: "Gespeichert", beginner: "Gespeichert" } },
    unavailable: { label: { normal: "Anzeige nicht verfügbar", beginner: "Anzeige nicht verfügbar" } },
  },
  projection: {
    parallel: { label: { normal: "Parallel", beginner: "Parallel" } },
    orthographic: { label: { normal: "Orthografisch", beginner: "Orthografisch" } },
    axonometric: { label: { normal: "Axonometrie", beginner: "Axonometrie" } },
    axonometricIsometric: { label: { normal: "Isometrie", beginner: "Isometrie" } },
    axonometricDimetric: { label: { normal: "Dimetrie", beginner: "Dimetrie" } },
    axonometricTrimetric: { label: { normal: "Trimetrie", beginner: "Trimetrie" } },
    oblique: { label: { normal: "Schrägprojektion", beginner: "Schrägprojektion" } },
    obliqueCabinet: { label: { normal: "Kabinett", beginner: "Kabinett" } },
    obliqueCavalier: { label: { normal: "Kavalier", beginner: "Kavalier" } },
    obliqueMilitary: { label: { normal: "Militär", beginner: "Militär" } },
    perspective: { label: { normal: "Perspektive", beginner: "Perspektive" } },
    onePoint: { label: { normal: "1-Punkt", beginner: "1-Punkt" } },
    twoPoint: { label: { normal: "2-Punkt", beginner: "2-Punkt" } },
    threePoint: { label: { normal: "3-Punkt", beginner: "3-Punkt" } },
    curvilinear: { label: { normal: "Kurvilinear", beginner: "Kurvilinear" } },
    curvilinearFisheye: { label: { normal: "Fischauge", beginner: "Fischauge" } },
    curvilinearPanini: { label: { normal: "Panini", beginner: "Panini" } },
    viewPlan: { label: { normal: "Grundriss", beginner: "Grundriss" } },
    viewTop: { label: { normal: "Draufsicht", beginner: "Draufsicht" } },
    viewBottom: { label: { normal: "Untersicht", beginner: "Untersicht" } },
    viewFront: { label: { normal: "Vorderansicht", beginner: "Vorderansicht" } },
    viewBack: { label: { normal: "Rückansicht", beginner: "Rückansicht" } },
    viewLeft: { label: { normal: "Ansicht links", beginner: "Ansicht links" } },
    viewRight: { label: { normal: "Ansicht rechts", beginner: "Ansicht rechts" } },
    free: { label: { normal: "3D", beginner: "3D" } },
  },
} satisfies Pick<UiTranslationSchema["ui"], "nav" | "search" | "palette" | "rowControlFocus" | "windowFocus" | "panel" | "tree" | "find" | "fullscreen" | "mobilePanel" | "panelToggle" | "display" | "projection">;

/** 🖥️ Shell navigation, search, panel and display chrome labels (`en`). */
export const shellChromeEn = {
  nav: {
    back: {
      label: {
        normal: "Go back",
        beginner: "Go back",
      },
    },
    forward: {
      label: {
        normal: "Go forward",
        beginner: "Go forward",
      },
    },
    up: {
      label: {
        normal: "Go up one level",
        beginner: "Go up one level",
      },
    },
  },
  search: {
    toggle: {
      label: {
        normal: "Search",
        beginner: "Search",
      },
    },
    close: {
      label: {
        normal: "Close search",
        beginner: "Close search",
      },
    },
    title: {
      label: {
        normal: "Search",
        beginner: "Search",
      },
    },
    description: {
      label: {
        normal: "Search for items",
        beginner: "Search for items",
      },
    },
    placeholder: {
      label: {
        normal: "Search...",
        beginner: "Search...",
      },
    },
    empty: {
      label: {
        normal: "No results found.",
        beginner: "No results found.",
      },
    },
    category: {
      panels: { label: { normal: "Panels", beginner: "Panels" } },
      windows: { label: { normal: "Windows", beginner: "Windows" } },
      catalogue: { label: { normal: "Catalogue", beginner: "Catalogue" } },
      // 🏠️ "Space" here is a deliberate, deferred duplicate of the host plugin's own manifest label
      // (`App::builder(S_PLAY_APP_ID, LocalizedLabel::native("Space", "Space"))`,
      // ✏️s/🔌️plugins/🪐️space/⚙️engine/🪐️space/🦀️.rs:869) — reading it from there via
      // `resolveManifestLabel(hostApp.label, …)` (the same pattern `appWindowLabel` already uses)
      // is the correct fix, EXCEPT `ShellHost/🟦️.tsx`'s `hostApp` lookup (line ~1132,
      // `manifest.apps.find(app => app.id === hostConfig?.hostAppId)`) is ALREADY always
      // `undefined`: `hostConfig.hostAppId` is the raw Cargo.toml `host = { shell = "studio" }`
      // alias, never the real dialect-derived `AppDefinition.id`
      // (`s.space.studio@1/*#editor`) — a pre-existing bug the same file's own w4-h comment
      // (lines 4112-4121) already documents and declines to fix. Wiring this label to
      // `hostApp?.label` today would render an EMPTY category header, not "Space" — a regression.
      // Fix plan (needs a new field, not a string-matching workaround): add
      // `AppDefinition.host_role: Option<HostRole>` (`Landing`/`Host`) in
      // `🧰️framework/🔨️modules/🛂️manifest/🦀️.rs` (~3034), a `.host_role(...)` builder
      // method on `AppBuilder`/forwarded by `EditorBuilder`/`ViewerBuilder`
      // (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`), set it in
      // `create_home_app()`/`create_space_app()`, regenerate the TS mirror, then have
      // `ShellHost/🟦️.tsx:1132-1133` match on `hostRole` instead of the broken id
      // comparison. See
      // `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️29/STUBS-AND-PLACEHOLDERS-COMPLETION/📓️hostapp-label-layering.md`.
      hostApp: { label: { normal: "Space", beginner: "Space" } },
      navigation: { label: { normal: "Navigation", beginner: "Navigation" } },
    },
  },
  palette: {
    undo: { label: { normal: "Undo", beginner: "Undo" } },
    redo: { label: { normal: "Redo", beginner: "Redo" } },
    goHome: { label: { normal: "Go Home", beginner: "Go Home" } },
    spawnPrefix: { label: { normal: "Spawn", beginner: "Spawn" } },
  },
  rowControlFocus: {
    refused: { label: { normal: "This row has nothing to edit", beginner: "This row has nothing to edit" } },
  },
  windowFocus: {
    raised: { label: { normal: "{{name}} window focused", beginner: "{{name}} window focused" } },
    opened: { label: { normal: "{{name}} window opened and focused", beginner: "{{name}} window opened and focused" } },
    refused: { label: { normal: "The {{name}} window cannot be shown here", beginner: "The {{name}} window cannot be shown here" } },
    unavailable: { label: { normal: "The {{name}} window is not part of the {{device}} layout", beginner: "The {{name}} window is not part of the {{device}} layout" } },
    device: {
      desktop: { label: { normal: "desktop", beginner: "desktop" } },
      mobile: { label: { normal: "mobile", beginner: "mobile" } },
      tablet: { label: { normal: "tablet", beginner: "tablet" } },
    },
  },
  panel: {
    artifact: { label: { normal: "Artifact", beginner: "Artifact" } },
    catalogue: { label: { normal: "Catalogue", beginner: "Catalogue" } },
    inspection: { label: { normal: "Inspection", beginner: "Inspection" } },
    parameters: { label: { normal: "Parameters", beginner: "Parameters" } },
    artifactEmpty: { label: { normal: "—", beginner: "—" } },
    sync: { label: { normal: "Sync", beginner: "Sync" } },
    actions: { label: { normal: "Actions", beginner: "Actions" } },
    history: { label: { normal: "History", beginner: "History" } },
  },
  tree: {
    drag: {
      sort: { label: { normal: "Reorder", beginner: "Reorder row" } },
      sortTarget: { label: { normal: "Click and hold left click to drag {{target}}", beginner: "Click and hold left click to drag {{target}}" } },
      transfer: { label: { normal: "Drag to window", beginner: "Drag into a window" } },
      transferTarget: { label: { normal: "Click and hold left click to drag {{target}}", beginner: "Click and hold left click to drag {{target}}" } },
    },
    tabGroups: { label: { normal: "{{target}} groups", beginner: "{{target}} groups" } },
    tabsAll: { label: { normal: "All panels", beginner: "All panels" } },
    previousBranch: { label: { normal: "Previous branch", beginner: "Previous branch" } },
    nextBranch: { label: { normal: "Next branch", beginner: "Next branch" } },
    tabsEarlier: { label: { normal: "Show earlier tabs", beginner: "Show earlier tabs" } },
    tabsLater: { label: { normal: "Show more tabs", beginner: "Show more tabs" } },
  },
  find: {
    toggle: {
      label: {
        normal: "Find",
        beginner: "Find in view",
      },
    },
    title: {
      label: {
        normal: "Find",
        beginner: "Find",
      },
    },
    description: {
      label: {
        normal: "Find items in this view",
        beginner: "Find items in this view",
      },
    },
    placeholder: {
      label: {
        normal: "Find...",
        beginner: "Find...",
      },
    },
    empty: {
      label: {
        normal: "No results found.",
        beginner: "No results found.",
      },
    },
  },
  fullscreen: {
    toggle: {
      label: {
        normal: "Fullscreen",
        beginner: "Fullscreen",
      },
    },
    exit: {
      label: {
        normal: "Exit Fullscreen",
        beginner: "Exit Fullscreen",
      },
    },
  },
  mobilePanel: {
    toggle: {
      label: {
        normal: "Panel",
        beginner: "Panel",
      },
    },
    app: {
      label: {
        normal: "App",
        beginner: "App",
      },
    },
  },
  panelToggle: {
    topLeft: {
      label: {
        normal: "Top Left",
        beginner: "Top Left",
      },
    },
    topRight: {
      label: {
        normal: "Top Right",
        beginner: "Top Right",
      },
    },
    bottomLeft: {
      label: {
        normal: "Bottom Left",
        beginner: "Bottom Left",
      },
    },
    bottomRight: {
      label: {
        normal: "Bottom Right",
        beginner: "Bottom Right",
      },
    },
    display: {
      label: {
        normal: "Display",
        beginner: "Display",
      },
    },
    command: {
      label: {
        normal: "Command",
        beginner: "Command",
      },
    },
    tool: {
      label: {
        normal: "Tool",
        beginner: "Tool",
      },
    },
    overview: {
      label: {
        normal: "Overview",
        beginner: "Overview",
      },
    },
    workbench: {
      label: {
        normal: "Workbench",
        beginner: "Workbench",
      },
    },
    details: {
      label: {
        normal: "Details",
        beginner: "Details",
      },
    },
    settings: {
      label: {
        normal: "Settings",
        beginner: "Settings",
      },
    },
    chat: {
      label: {
        normal: "Chat",
        beginner: "Chat",
      },
    },
    plugins: {
      label: {
        normal: "Plugins",
        beginner: "Plugins",
      },
    },
    taskManager: {
      label: {
        normal: "Tasks",
        beginner: "Tasks",
      },
    },
  },
  display: {
    tab: {
      windows: { label: { normal: "Windows", beginner: "Windows" } },
      layout: { label: { normal: "Layout", beginner: "Layout" } },
    },
    saveLayout: { label: { normal: "Save layout", beginner: "Save layout" } },
    saveLayoutPlaceholder: { label: { normal: "Layout name", beginner: "Layout name" } },
    saveCurrentLayout: { label: { normal: "Save current layout", beginner: "Save current layout" } },
    deleteLayout: { label: { normal: "Delete", beginner: "Delete" } },
    emptyShell: {
      label: {
        normal: "Drag windows from Display in the navbar, or restore a saved layout.",
        beginner: "Drag windows from Display in the navbar, or restore a saved layout.",
      },
    },
    layouts: { label: { normal: "Layouts", beginner: "Layouts" } },
    saved: { label: { normal: "Saved", beginner: "Saved" } },
    unavailable: { label: { normal: "Display unavailable", beginner: "Display unavailable" } },
  },
  projection: {
    parallel: { label: { normal: "Parallel", beginner: "Parallel" } },
    orthographic: { label: { normal: "Orthographic", beginner: "Orthographic" } },
    axonometric: { label: { normal: "Axonometric", beginner: "Axonometric" } },
    axonometricIsometric: { label: { normal: "Isometric", beginner: "Isometric" } },
    axonometricDimetric: { label: { normal: "Dimetric", beginner: "Dimetric" } },
    axonometricTrimetric: { label: { normal: "Trimetric", beginner: "Trimetric" } },
    oblique: { label: { normal: "Oblique", beginner: "Oblique" } },
    obliqueCabinet: { label: { normal: "Cabinet", beginner: "Cabinet" } },
    obliqueCavalier: { label: { normal: "Cavalier", beginner: "Cavalier" } },
    obliqueMilitary: { label: { normal: "Military", beginner: "Military" } },
    perspective: { label: { normal: "Perspective", beginner: "Perspective" } },
    onePoint: { label: { normal: "1-Point", beginner: "1-Point" } },
    twoPoint: { label: { normal: "2-Point", beginner: "2-Point" } },
    threePoint: { label: { normal: "3-Point", beginner: "3-Point" } },
    curvilinear: { label: { normal: "Curvilinear", beginner: "Curvilinear" } },
    curvilinearFisheye: { label: { normal: "Fisheye", beginner: "Fisheye" } },
    curvilinearPanini: { label: { normal: "Panini", beginner: "Panini" } },
    viewPlan: { label: { normal: "Plan", beginner: "Plan" } },
    viewTop: { label: { normal: "Top", beginner: "Top" } },
    viewBottom: { label: { normal: "Bottom", beginner: "Bottom" } },
    viewFront: { label: { normal: "Front", beginner: "Front" } },
    viewBack: { label: { normal: "Back", beginner: "Back" } },
    viewLeft: { label: { normal: "Left", beginner: "Left" } },
    viewRight: { label: { normal: "Right", beginner: "Right" } },
    free: { label: { normal: "3D", beginner: "3D" } },
  },
} satisfies Pick<UiTranslationSchema["ui"], "nav" | "search" | "palette" | "rowControlFocus" | "windowFocus" | "panel" | "tree" | "find" | "fullscreen" | "mobilePanel" | "panelToggle" | "display" | "projection">;
