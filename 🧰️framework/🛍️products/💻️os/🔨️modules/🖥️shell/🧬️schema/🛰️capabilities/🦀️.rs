//! 🛰️ Capabilities of the shell schema: the capability record, the command catalog and the capability listing an MCP gateway advertises. See [`super`].

use super::*;

//#region 🛰️ShellCapability
/// 🗣️ One capability text in every supported language; there is no default language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[value(crate = "::protocol::value")]
pub struct CapabilityText {
    pub en: String,
    pub de: String,
}

impl CapabilityText {
    fn new((en, de): (&str, &str)) -> Self {
        Self { en: en.to_string(), de: de.to_string() }
    }
}

/// 🛰️ One machine-readable descriptor per [`ShellCommand`] variant — what an MCP gateway (a later
/// packet) compiles into its tool catalog. Defined locally (packet §3: "do NOT depend on the
/// gateway crate or on `🛂️manifest`").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::protocol::value", rename_all = "camelCase")]
pub struct ShellCapability {
    /// 🧊️ Stable dotted id, e.g. `ui.window.focus`. Reuses the wgpu shell's existing informal
    /// `shell.*` verb strings where one already names this exact mutation (see
    /// `📓️terra-P9-report.md` "existing-verb → variant mapping" for the full table); coined fresh,
    /// domain-shaped, where no verb existed yet.
    pub id: String,
    pub title: CapabilityText,
    pub description: CapabilityText,
    /// 🧾️ JSON Schema for this variant's payload (schemars-derived from [`ShellCommand`]).
    #[value(with = "json_value_bridge")]
    pub schema: JsonValue,
    /// ✅️ True for commands that only stage/observe data (no mutation with externally-visible
    /// consequence beyond the field itself) — none of today's commands are observable-only, this
    /// flag exists for the gateway to distinguish future read-modeling commands if any are added.
    pub observable_only: bool,
    /// ⛔️ True when the command loses data or removes something that no shell command brings back; a
    /// gateway runs it only with a human approval.
    pub destructive: bool,
}

struct CommandMeta {
    pub(super) id: &'static str,
    pub(super) title: (&'static str, &'static str),
    pub(super) description: (&'static str, &'static str),
    observable_only: bool,
    destructive: bool,
}

/// 🆔 Returns the [`ShellCapability::id`] for a command instance — used by [`reduce`] to stamp
/// [`ShellEvent::Applied`]. Declaration order here MUST match [`ShellCommand`]'s declaration
/// order and [`SHELL_COMMAND_CATALOG`]'s order; `shell_capabilities_declaration_order_matches_enum`
/// guards this.
pub(crate) fn capability_id_for(command: &ShellCommand) -> String {
    let index = match command {
        ShellCommand::RegisterLoadedPlugin { .. } => 0,
        ShellCommand::UnregisterLoadedPlugin { .. } => 1,
        ShellCommand::SetPluginStatus { .. } => 2,
        ShellCommand::SetPluginSupervisorState { .. } => 3,
        ShellCommand::SetActiveSession { .. } => 4,
        ShellCommand::SetSessionError { .. } => 5,
        ShellCommand::SetAppLabelOverride { .. } => 6,
        ShellCommand::SetActionPaneFolded { .. } => 7,
        ShellCommand::SetActionPaneExpanded { .. } => 8,
        ShellCommand::StageActionArg { .. } => 9,
        ShellCommand::ResetActionArgs { .. } => 10,
        ShellCommand::SetActiveUtility { .. } => 11,
        ShellCommand::SetActiveTool { .. } => 12,
        ShellCommand::SetCommandExpanded { .. } => 13,
        ShellCommand::StageCommandArg { .. } => 14,
        ShellCommand::ResetCommandArgs { .. } => 15,
        ShellCommand::SetPanelVisible { .. } => 16,
        ShellCommand::SetPanelSize { .. } => 17,
        ShellCommand::SetPanelPath { .. } => 18,
        ShellCommand::SetDockOverride { .. } => 19,
        ShellCommand::SetPanelPathMemory { .. } => 20,
        ShellCommand::SetTreeOpenState { .. } => 21,
        ShellCommand::HydrateDockUi { .. } => 22,
        ShellCommand::ResetDock => 23,
        ShellCommand::FocusWindow { .. } => 24,
        ShellCommand::SetShellLayout { .. } => 25,
        ShellCommand::SetActiveExample { .. } => 26,
        ShellCommand::SetMobilePanelPath { .. } => 27,
        ShellCommand::SetMobilePanelVisible { .. } => 28,
        ShellCommand::SetExtraWindows { .. } => 29,
        ShellCommand::SetWindowTitle { .. } => 30,
        ShellCommand::SetWindowIcon { .. } => 31,
        ShellCommand::SetSearchOpen { .. } => 32,
        ShellCommand::SetFindOpen { .. } => 33,
        ShellCommand::AutoStartIntroduction { .. } => 34,
        ShellCommand::SetIntroductionStep { .. } => 35,
        ShellCommand::CompleteIntroductionInteraction { .. } => 36,
        ShellCommand::OpenDialog { .. } => 37,
        ShellCommand::CloseDialog { .. } => 38,
        ShellCommand::ShowTransientNotice { .. } => 39,
        ShellCommand::DismissTransientNotice => 40,
        ShellCommand::SetOpenWithFocusRole { .. } => 41,
        ShellCommand::SetActiveTutorial { .. } => 42,
        ShellCommand::SetUiLocale { .. } => 43,
        ShellCommand::SetUiThemeId { .. } => 44,
        ShellCommand::SetUiAppearance { .. } => 45,
        ShellCommand::SetUiDriverDraft { .. } => 46,
        ShellCommand::SetUiThemeDraft { .. } => 47,
        ShellCommand::SetSyncBackboneUri { .. } => 48,
        ShellCommand::SetSyncCardKind { .. } => 49,
        ShellCommand::SetSyncDraftPath { .. } => 50,
        ShellCommand::SetDocumentSyncStatus { .. } => 51,
        ShellCommand::SetDocumentInferencePort { .. } => 52,
        ShellCommand::ClearDocumentInferencePort { .. } => 53,
        ShellCommand::SetMergePolicy { .. } => 54,
        ShellCommand::SetConflicts { .. } => 55,
        ShellCommand::SelectConflict { .. } => 56,
        ShellCommand::ResolveConflict { .. } => 57,
        ShellCommand::SetStorageScope { .. } => 58,
        ShellCommand::SetOpeningPreference { .. } => 59,
        ShellCommand::SetUiLayout { .. } => 60,
        ShellCommand::SetUiTerminology { .. } => 61,
        ShellCommand::SetOperationRevealDelay { .. } => 62,
        ShellCommand::SetKeybinding { .. } => 63,
        ShellCommand::ResetKeybinding { .. } => 64,
    };
    SHELL_COMMAND_CATALOG[index].id.to_string()
}

/// 🗂️ One entry per [`ShellCommand`] variant, in declaration order. `id`s reuse the wgpu shell's
/// existing `shell.*` verb strings where one already exists for this exact mutation (see
/// `📓️terra-P9-report.md`), and are coined fresh in the same dotted-noun style otherwise.
const SHELL_COMMAND_CATALOG: [CommandMeta; 65] = [
    CommandMeta { id: "plugin.register", title: ("Register Loaded Plugin", "Geladenes Plugin registrieren"), description: ("Add or replace a plugin's registry entry.", "Fügt den Registereintrag eines Plugins hinzu oder ersetzt ihn."), observable_only: false, destructive: true },
    CommandMeta { id: "plugin.unregister", title: ("Unregister Loaded Plugin", "Geladenes Plugin entfernen"), description: ("Remove a plugin's registry entry.", "Entfernt den Registereintrag eines Plugins."), observable_only: false, destructive: true },
    CommandMeta { id: "plugin.setStatus", title: ("Set Plugin Status", "Plugin-Status setzen"), description: ("Set a plugin panel's open/collapsed/error status.", "Setzt den Status eines Plugin-Panels: offen, eingeklappt oder Fehler."), observable_only: false, destructive: true },
    CommandMeta { id: "plugin.setSupervisorState", title: ("Set Plugin Supervisor State", "Plugin-Überwachungsstatus setzen"), description: ("Update a plugin's resource/failure monitoring summary.", "Aktualisiert die Überwachungsangaben eines Plugins zu Ressourcen und Fehlern."), observable_only: false, destructive: true },
    CommandMeta { id: "plugin.setActiveSession", title: ("Set Active Session", "Aktive Sitzung setzen"), description: ("Switch the active app instance binding.", "Wechselt die Bindung an die aktive App-Instanz."), observable_only: false, destructive: false },
    CommandMeta { id: "plugin.setSessionError", title: ("Set Session Error", "Sitzungsfehler setzen"), description: ("Set or clear the top-level shell error message.", "Setzt oder löscht die Fehlermeldung der Oberfläche."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.app.setLabelOverride", title: ("Set App Label Override", "App-Beschriftung überschreiben"), description: ("Set or clear one app-specific label customization.", "Setzt oder löscht eine app-spezifische Beschriftung."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.action.fold", title: ("Set Action Pane Folded", "Aktionsleiste ein- oder ausklappen"), description: ("Collapse or expand a window's action rail.", "Klappt die Aktionsleiste eines Fensters ein oder aus."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.action.expand", title: ("Set Action Pane Expanded", "Aktionsformular öffnen"), description: ("Open or close a window's action arg form.", "Öffnet oder schliesst das Parameterformular einer Fensteraktion."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.action.stageArg", title: ("Stage Action Arg", "Aktionsparameter vormerken"), description: ("Buffer one action argument value.", "Merkt den Wert eines Aktionsparameters vor."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.action.reset", title: ("Reset Action Args", "Aktionsparameter zurücksetzen"), description: ("Clear all staged args for one action.", "Löscht alle vorgemerkten Parameter einer Aktion."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.window.setActiveUtility", title: ("Set Active Utility", "Aktives Hilfswerkzeug setzen"), description: ("Switch a window's host-owned active utility.", "Wechselt das aktive Hilfswerkzeug eines Fensters."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.tool.setActive", title: ("Set Active Tool", "Aktives Werkzeug setzen"), description: ("Switch the host-owned active mode tool.", "Wechselt das aktive Werkzeug des Modus."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.command.expand", title: ("Set Command Expanded", "Befehlsformular öffnen"), description: ("Open or close a command palette entry's arg form.", "Öffnet oder schliesst das Parameterformular eines Palettenbefehls."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.command.stageArg", title: ("Stage Command Arg", "Befehlsparameter vormerken"), description: ("Buffer one command palette argument value.", "Merkt den Wert eines Befehlsparameters vor."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.command.reset", title: ("Reset Command Args", "Befehlsparameter zurücksetzen"), description: ("Clear all staged args for one command.", "Löscht alle vorgemerkten Parameter eines Befehls."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.panelToggle", title: ("Set Panel Visible", "Panel ein- oder ausblenden"), description: ("Show or hide a docked panel.", "Blendet ein angedocktes Panel ein oder aus."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.panel.setSize", title: ("Set Panel Size", "Panelgrösse setzen"), description: ("Resize a docked panel.", "Ändert die Grösse eines angedockten Panels."), observable_only: false, destructive: false },
    CommandMeta { id: "shell.panel.tab", title: ("Set Panel Path", "Panel-Pfad setzen"), description: ("Navigate a docked panel's breadcrumb.", "Navigiert die Tabs eines angedockten Panels."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.dock.setOverride", title: ("Set Dock Override", "Eigene Dock-Anordnung setzen"), description: ("Persist a user dock rearrangement.", "Speichert eine eigene Anordnung der Docks."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.panel.setPathMemory", title: ("Set Panel Path Memory", "Panel-Pfad merken"), description: ("Remember (or forget) a drill-down tab per panel.", "Merkt oder vergisst den gewählten Untertab eines Panels."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.tree.setOpenState", title: ("Set Tree Open State", "Baumabschnitt öffnen"), description: ("Expand or collapse a tree section.", "Klappt einen Baumabschnitt auf oder zu."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.dock.hydrate", title: ("Hydrate Dock UI", "Dock-Zustand wiederherstellen"), description: ("Restore dock layout and panel visibility from a snapshot.", "Stellt Anordnung und Sichtbarkeit der Panels aus einer Momentaufnahme her."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.dock.reset", title: ("Reset Dock", "Dock zurücksetzen"), description: ("Clear the dock override, returning to the default layout.", "Verwirft die eigene Anordnung und stellt den Standard her."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.window.focus", title: ("Focus Window", "Fenster fokussieren"), description: ("Change the focused window instance.", "Wechselt das fokussierte Fenster."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.shell.setLayout", title: ("Set Shell Layout", "Fensteranordnung setzen"), description: ("Change the window split/stack arrangement.", "Ändert die Teilung und Stapelung der Fenster."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.example.setActive", title: ("Set Active Example", "Aktives Beispiel setzen"), description: ("Switch the active catalog example.", "Wechselt das aktive Beispiel aus dem Katalog."), observable_only: false, destructive: true },
    CommandMeta { id: "ui.mobile.setPanelPath", title: ("Set Mobile Panel Path", "Mobilen Panel-Pfad setzen"), description: ("Change the mobile panel breadcrumb.", "Ändert die Navigation des mobilen Panels."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.mobile.setPanelVisible", title: ("Set Mobile Panel Visible", "Mobiles Panel ein- oder ausblenden"), description: ("Show or hide the mobile panel.", "Blendet das mobile Panel ein oder aus."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.window.setExtraWindows", title: ("Set Extra Windows", "Zusätzliche Fenster setzen"), description: ("Replace the spawned extra window list.", "Ersetzt die Liste der zusätzlich geöffneten Fenster."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.window.setTitle", title: ("Set Window Title", "Fenstertitel setzen"), description: ("Set a live window title override.", "Überschreibt den Titel eines Fensters."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.window.setIcon", title: ("Set Window Icon", "Fenstersymbol setzen"), description: ("Set a live window icon override.", "Überschreibt das Symbol eines Fensters."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.search.setOpen", title: ("Set Search Open", "Suche öffnen"), description: ("Show or hide the global search panel.", "Blendet die globale Suche ein oder aus."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.find.setOpen", title: ("Set Find Open", "Suche im Fenster öffnen"), description: ("Show or hide the find-in-window panel.", "Blendet die Suche im Fenster ein oder aus."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.introduction.autoStart", title: ("Auto-Start Introduction", "Einführung automatisch starten"), description: ("Mark a walkthrough as auto-started this session.", "Merkt, dass eine Einführung in dieser Sitzung automatisch gestartet wurde."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.introduction.setStep", title: ("Set Introduction Step", "Einführungsschritt setzen"), description: ("Change the walkthrough step index.", "Wechselt den Schritt der Einführung."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.introduction.completeInteraction", title: ("Complete Introduction Interaction", "Einführungsinteraktion abschliessen"), description: ("Mark one walkthrough step interaction done.", "Markiert eine Interaktion eines Einführungsschritts als erledigt."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.dialog.open", title: ("Open Dialog", "Dialog öffnen"), description: ("Push a dialog onto the open-dialog stack.", "Legt einen Dialog auf den Stapel offener Dialoge."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.dialog.close", title: ("Close Dialog", "Dialog schliessen"), description: ("Pop a dialog off the open-dialog stack (top, or by id).", "Schliesst den obersten oder den benannten Dialog."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.notice.show", title: ("Show Transient Notice", "Hinweis anzeigen"), description: ("Show a non-blocking auto-dismiss notice.", "Zeigt einen nicht blockierenden, sich selbst schliessenden Hinweis."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.notice.dismiss", title: ("Dismiss Transient Notice", "Hinweis schliessen"), description: ("Dismiss the current transient notice.", "Schliesst den aktuellen Hinweis."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.open.setFocusRole", title: ("Set Open-With Focus Role", "Rolle für «Öffnen mit» hervorheben"), description: ("Set which role group the Open panel focuses.", "Bestimmt, welche Rollengruppe die Standard-Apps zuerst zeigen."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.tutorial.setActive", title: ("Set Active Tutorial", "Aktives Tutorial setzen"), description: ("Switch the active video tutorial.", "Wechselt das laufende Tutorial."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.locale.set", title: ("Set Interface Language", "Sprache der Oberfläche setzen"), description: ("Switch the interface language of this shell.", "Wechselt die Sprache dieser Oberfläche."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.theme.set", title: ("Set Theme", "Thema setzen"), description: ("Switch the interface theme of this shell.", "Wechselt das Thema dieser Oberfläche."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.appearance.set", title: ("Set Appearance", "Erscheinungsbild setzen"), description: ("Switch between system, light and dark appearance.", "Wechselt zwischen System, hell und dunkel."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.driver.setDraft", title: ("Set UI Driver Draft", "Entwurf des UI-Treibers setzen"), description: ("Set or clear the in-progress driver editor draft.", "Setzt oder löscht den Entwurf im Treiber-Editor."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.theme.setDraft", title: ("Set UI Theme Draft", "Themenentwurf setzen"), description: ("Set or clear the in-progress theme editor draft.", "Setzt oder löscht den Entwurf im Themen-Editor."), observable_only: false, destructive: false },
    CommandMeta { id: "sync.setBackboneUri", title: ("Set Sync Backbone URI", "Sync-Adresse setzen"), description: ("Set or clear the hub document sync backbone URI.", "Setzt oder löscht die Adresse der Dokumentsynchronisation."), observable_only: false, destructive: true },
    CommandMeta { id: "sync.setCardKind", title: ("Set Sync Card Kind", "Art des Check-in-Ziels setzen"), description: ("Set or clear the check-in target type.", "Setzt oder löscht die Art des Check-in-Ziels."), observable_only: false, destructive: false },
    CommandMeta { id: "sync.setDraftPath", title: ("Set Sync Draft Path", "Entwurfspfad setzen"), description: ("Set the work-in-progress check-in path.", "Setzt den Pfad des laufenden Check-ins."), observable_only: false, destructive: false },
    CommandMeta { id: "sync.setDocumentStatus", title: ("Set Document Sync Status", "Sync-Status eines Dokuments setzen"), description: ("Set one document's sync health.", "Setzt den Synchronisationszustand eines Dokuments."), observable_only: false, destructive: false },
    CommandMeta { id: "inference.setDocumentPort", title: ("Set Document Inference Port", "Inferenz-Status eines Dokuments setzen"), description: ("Replace one document's ephemeral inference-port state.", "Ersetzt den flüchtigen Inferenz-Status eines Dokuments."), observable_only: false, destructive: false },
    CommandMeta { id: "inference.clearDocumentPort", title: ("Clear Document Inference Port", "Inferenz eines Dokuments beenden"), description: ("Retire one document's ephemeral inference-port state.", "Beendet den flüchtigen Inferenz-Status eines Dokuments."), observable_only: false, destructive: true },
    CommandMeta { id: "merge.setPolicy", title: ("Set Merge Policy", "Merge-Richtlinie setzen"), description: ("Set the conflict resolution strategy.", "Setzt die Strategie zur Konfliktauflösung."), observable_only: false, destructive: false },
    CommandMeta { id: "merge.setConflicts", title: ("Set Conflicts", "Konfliktliste setzen"), description: ("Replace the open conflict roster.", "Ersetzt die Liste offener Konflikte."), observable_only: false, destructive: false },
    CommandMeta { id: "merge.selectConflict", title: ("Select Conflict", "Konflikt auswählen"), description: ("Select a conflict for preview.", "Wählt einen Konflikt zur Vorschau aus."), observable_only: false, destructive: false },
    CommandMeta { id: "merge.resolveConflict", title: ("Resolve Conflict", "Konflikt entscheiden"), description: ("Accept or discard the change of one open conflict.", "Übernimmt oder verwirft die Änderung eines offenen Konflikts."), observable_only: false, destructive: true },
    CommandMeta { id: "host.setStorageScope", title: ("Set Storage Scope", "Speicherort setzen"), description: ("Select the shell state storage backend.", "Wählt, wo der Zustand der Oberfläche gespeichert wird."), observable_only: false, destructive: false },
    CommandMeta { id: "host.setOpeningPreference", title: ("Set Opening Preference", "Standard-App setzen"), description: ("Set or clear the default app/dialect for a role.", "Setzt oder löscht die Standard-App für eine Rolle."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.layout.set", title: ("Set Interface Layout", "Layout der Oberfläche setzen"), description: ("Switch between the desktop and tablet layout.", "Wechselt zwischen Desktop- und Tablet-Layout."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.terminology.set", title: ("Set Terminology", "Terminologie setzen"), description: ("Switch the terminology of the interface labels.", "Wechselt die Terminologie der Beschriftungen."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.revealDelay.set", title: ("Set Progress Reveal Delay", "Verzögerung der Fortschrittsanzeige setzen"), description: ("Set how long an operation runs before its progress shows; null restores the default.", "Legt fest, wie lange ein Vorgang läuft, bevor sein Fortschritt erscheint; null stellt den Standard wieder her."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.keybinding.set", title: ("Set Keyboard Shortcut", "Tastenkürzel setzen"), description: ("Bind chords to one control; refused when another control already owns a chord.", "Weist einer Steuerung Tasten zu; abgelehnt, wenn eine andere Steuerung sie bereits belegt."), observable_only: false, destructive: false },
    CommandMeta { id: "ui.keybinding.reset", title: ("Reset Keyboard Shortcut", "Tastenkürzel zurücksetzen"), description: ("Restore the default shortcut of one control.", "Stellt das Standard-Tastenkürzel einer Steuerung wieder her."), observable_only: false, destructive: false },
];

/// 🛰️ Every [`ShellCommand`] variant's machine-readable descriptor, in declaration order.
pub fn shell_capabilities() -> Vec<ShellCapability> {
    let root_schema = schemars::schema_for!(ShellCommand);
    let root_value = serde_json::to_value(&root_schema).unwrap_or(serde_json::Value::Null);
    let one_of = root_value.get("oneOf").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    SHELL_COMMAND_CATALOG
        .iter()
        .enumerate()
        .map(|(index, meta)| ShellCapability {
            id: meta.id.to_string(),
            title: CapabilityText::new(meta.title),
            description: CapabilityText::new(meta.description),
            schema: one_of.get(index).cloned().unwrap_or(serde_json::Value::Null),
            observable_only: meta.observable_only,
            destructive: meta.destructive,
        })
        .collect()
}
//#endregion 🛰️ShellCapability
