//! 🗨️ Every sentence the rewriting editor says, in English and German. `{0}` and `{1}` are filled by the caller.

use semio_ui_locale::{Locale, LocalizedLabel};

macro_rules! messages {
    ($($name:ident => ($en:literal, $de:literal)),* $(,)?) => {
        /// 🔤️ One editor sentence.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Message { $($name),* }

        impl Message {
            /// 🧮️ Every sentence.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// 🌐️ Both translations of the sentence.
            pub const fn pair(self) -> (&'static str, &'static str) {
                match self { $(Self::$name => ($en, $de)),* }
            }
        }
    };
}

messages! {
    Preserve => ("Keep", "Behalten"),
    Delete => ("Delete", "Löschen"),
    Create => ("Create", "Erzeugen"),
    Forbid => ("Forbid", "Verbieten"),
    KeptMark => ("kept: matched and kept", "behalten: wird gesucht und behalten"),
    DeletedMark => ("deleted: matched and removed", "gelöscht: wird gesucht und entfernt"),
    CreatedMark => ("created: added by the rule", "erzeugt: wird von der Regel hinzugefügt"),
    ForbiddenMark => ("forbidden: must not exist", "verboten: darf nicht vorhanden sein"),
    MatchedMark => ("part of a match", "Teil eines Treffers"),
    FocusedMark => ("part of the selected match", "Teil des ausgewählten Treffers"),
    AddedMark => ("added", "hinzugefügt"),
    ChangedMark => ("changed", "geändert"),
    PropertyNode => ("Node {0} · property {1}", "Knoten {0} · Eigenschaft {1}"),
    PropertyEdge => ("Edge {0} · property {1}", "Kante {0} · Eigenschaft {1}"),
    PropertyRemoved => ("removed", "entfernt"),
    PropertyArray => ("array ({0} items)", "Liste ({0} Einträge)"),
    PropertyArrayOne => ("array (1 item)", "Liste (1 Eintrag)"),
    PropertyObject => ("object ({0} entries)", "Objekt ({0} Einträge)"),
    PropertyObjectOne => ("object (1 entry)", "Objekt (1 Eintrag)"),
    PropertyMore => ("{0} more property changes", "{0} weitere Eigenschaftsänderungen"),
    DeleteOnRight => ("Delete: keep on the left, remove when applied", "Löschen: links behalten, beim Anwenden entfernen"),
    DeleteOnLeft => ("Remove from the rule", "Aus der Regel entfernen"),
    AnyKind => ("any kind", "beliebige Art"),
    Kind => ("Kind", "Art"),
    Name => ("Name", "Name"),
    Role => ("Role", "Rolle"),
    Side => ("Rule side", "Regelseite"),
    LeftSide => ("Find", "Suchen"),
    RightSide => ("Replace", "Ersetzen"),
    Direction => ("Direction", "Richtung"),
    Ports => ("Ports", "Anschlüsse"),
    AddPort => ("Add port", "Anschluss hinzufügen"),
    RemovePort => ("Remove port", "Anschluss entfernen"),
    PortIn => ("input", "Eingang"),
    PortOut => ("output", "Ausgang"),
    PortUndirected => ("undirected", "ungerichtet"),
    Properties => ("Properties", "Eigenschaften"),
    Assignments => ("Assignments", "Zuweisungen"),
    AddAssignment => ("Set property (name=expression)", "Eigenschaft setzen (Name=Ausdruck)"),
    RemoveAssignment => ("Remove assignment", "Zuweisung entfernen"),
    Condition => ("Condition", "Bedingung"),
    GroupCondition => ("Condition of forbidden group {0}", "Bedingung der Verbotsgruppe {0}"),
    OnlyIf => ("if {0}", "wenn {0}"),
    KindMatched => ("Matched kind", "Gesuchte Art"),
    NewKind => ("New kind", "Neue Art"),
    PortKind => ("Port kind", "Anschlussart"),
    PortNewKind => ("New port kind", "Neue Anschlussart"),
    PortAfterStep => ("After a step: {0}", "Nach einem Schritt: {0}"),
    PortStays => ("kept", "bleibt"),
    PortRemoved => ("removed", "wird entfernt"),
    PortAdded => ("added", "wird hinzugefügt"),
    AnyPort => ("Any fitting port", "Beliebiger passender Anschluss"),
    FreePort => ("No edge may use it", "Keine Kante darf ihn verwenden"),
    AnyShort => ("any", "beliebig"),
    FreeShort => ("free", "frei"),
    ChangePort => ("Change port", "Anschluss ändern"),
    MorePorts => ("{0} more ports have no settings here.", "{0} weitere Anschlüsse haben hier keine Einstellungen."),
    EditExpression => ("Edit expression", "Ausdruck bearbeiten"),
    SaveExpression => ("Save expression", "Ausdruck speichern"),
    RevertExpression => ("Discard changes", "Änderungen verwerfen"),
    ExpressionAt => ("Cannot be read here: {0}", "Hier nicht lesbar: {0}"),
    Directed => ("Directed", "Gerichtet"),
    Ensure => ("Reuse an existing equal element", "Vorhandenes gleiches Element verwenden"),
    Match => ("Match", "Treffer"),
    MatchCount => ("Match {0} of {1}", "Treffer {0} von {1}"),
    OneMatch => ("1 match", "1 Treffer"),
    AllMatches => ("{0} matches", "{0} Treffer"),
    NoMatch => ("No match. Change the rule or the graph.", "Kein Treffer. Ändere die Regel oder den Graphen."),
    PreviousMatch => ("Previous match", "Vorheriger Treffer"),
    NextMatch => ("Next match", "Nächster Treffer"),
    EveryMatch => ("Show all matches", "Alle Treffer zeigen"),
    Searching => ("Searching for matches…", "Treffer werden gesucht…"),
    Running => ("Rewriting… step {0}", "Umschreiben… Schritt {0}"),
    GraphReadFailed => ("The working graph could not be read. The preview is unavailable.", "Der Arbeitsgraph konnte nicht gelesen werden. Die Vorschau ist nicht verfügbar."),
    Outdated => ("Outdated: a newer result is being computed.", "Veraltet: ein neueres Ergebnis wird berechnet."),
    ConvergedOnce => ("Finished after 1 step.", "Nach 1 Schritt beendet."),
    Converged => ("Finished after {0} steps.", "Nach {0} Schritten beendet."),
    CompletedOnce => ("Completed the requested step.", "Der verlangte Schritt wurde ausgeführt."),
    Completed => ("Completed the requested {0} steps.", "Die verlangten {0} Schritte wurden ausgeführt."),
    StepLimit => ("Stopped at the step limit of {0}. Raise the limit or make the rule consume its match.", "Beim Schrittlimit von {0} angehalten. Erhöhe das Limit oder lass die Regel ihren Treffer verbrauchen."),
    SizeLimit => ("Stopped at the size limit of {0} elements. Raise the limit or make the rule grow less.", "Beim Größenlimit von {0} Elementen angehalten. Erhöhe das Limit oder lass die Regel weniger wachsen."),
    MatchLimit => ("More than {0} matches. Raise the match limit or narrow the rule.", "Mehr als {0} Treffer. Erhöhe das Trefferlimit oder enge die Regel ein."),
    Cycle => ("Cycle: from step {0} the graph repeats every {1} steps. Break the cycle with a condition or a forbidden pattern.", "Zyklus: ab Schritt {0} wiederholt sich der Graph alle {1} Schritte. Durchbrich ihn mit einer Bedingung oder einem verbotenen Muster."),
    Cancelled => ("Cancelled. The last valid graph is shown.", "Abgebrochen. Der letzte gültige Graph wird gezeigt."),
    Refused => ("Refused: {0} Fix the rule to continue.", "Abgelehnt: {0} Korrigiere die Regel, um fortzufahren."),
    Invalid => ("The rule cannot run: {0}", "Die Regel kann nicht ausgeführt werden: {0}"),
    Step => ("Step {0} of {1}", "Schritt {0} von {1}"),
    EmptyRule => ("The rule is empty. Add a rule node, or choose an example above.", "Die Regel ist leer. Füge einen Regelknoten hinzu oder wähle oben ein Beispiel."),
    EmptyGraph => ("The graph is empty. Add nodes under Actions, or choose an example above.", "Der Graph ist leer. Füge unter Aktionen Knoten hinzu oder wähle oben ein Beispiel."),
    BoardPayloadLimit => ("This graph exceeds the board’s display data limit.", "Dieser Graph überschreitet das Datenlimit der Ansicht."),
    GraphPage => ("Page {0} of {1}", "Seite {0} von {1}"),
    PreviousGraphPage => ("Previous page", "Vorherige Seite"),
    NextGraphPage => ("Next page", "Nächste Seite"),
    GraphPageUnavailable => ("Page navigation is unavailable for this window.", "Die Seitennavigation ist für dieses Fenster nicht verfügbar."),
    GraphPageLimit => ("Some pages cannot be addressed.", "Einige Seiten können nicht aufgerufen werden."),
    GraphRecordsUnavailable => ("{0} nodes and {1} connections cannot be displayed.", "{0} Knoten und {1} Verbindungen können nicht angezeigt werden."),
    ShownPart => ("{0} of {1} nodes are shown.", "{0} von {1} Knoten sind sichtbar."),
    ShownPartEdges => ("{0} of {1} connections are shown.", "{0} von {1} Verbindungen sind sichtbar."),
    ShownPartBoth => ("{0} of {1} nodes and {2} of {3} connections are shown.", "{0} von {1} Knoten und {2} von {3} Verbindungen sind sichtbar."),
    PreviousStep => ("Previous step", "Vorheriger Schritt"),
    NextStep => ("Next step", "Nächster Schritt"),
    LatestStep => ("Show result", "Ergebnis zeigen"),
    Cancel => ("Cancel preview", "Vorschau abbrechen"),
    Restart => ("Run again", "Erneut ausführen"),
    Apply => ("Apply to graph", "Auf Graph anwenden"),
    ApplyUnfinished => ("Apply unfinished result anyway", "Unfertiges Ergebnis trotzdem anwenden"),
    ApplyNeedsConfirmation => ("This run did not finish. Confirm to apply the last valid graph.", "Dieser Lauf wurde nicht fertig. Bestätige, um den letzten gültigen Graphen anzuwenden."),
    ApplyTooLarge => ("One step of this rule changes more than fits into one edit. Match fewer elements.", "Ein Schritt dieser Regel ändert mehr, als in eine Bearbeitung passt. Triff weniger Elemente."),
    AppliedPart => ("The first {0} of {1} steps were applied, as many as fit into one edit. Apply again to continue.", "Die ersten {0} von {1} Schritten wurden angewendet, so viele wie in eine Bearbeitung passen. Wende erneut an, um fortzufahren."),
    ApplyChangesNothing => ("This result leaves the graph as it is, so there is nothing to apply.", "Dieses Ergebnis lässt den Graphen, wie er ist, deshalb gibt es nichts anzuwenden."),
    ApplyNotReady => ("There is no current result to apply yet.", "Es gibt noch kein aktuelles Ergebnis zum Anwenden."),
    Strategy => ("Strategy", "Strategie"),
    ModeOnce => ("Apply once", "Einmal anwenden"),
    ModeAll => ("Apply to all matches at once", "Auf alle Treffer zugleich anwenden"),
    ModeExhaustive => ("Repeat until no match remains", "Wiederholen, bis kein Treffer bleibt"),
    DanglingDelete => ("Delete edges left hanging", "Lose Kanten löschen"),
    DanglingRefuse => ("Refuse a match that leaves edges hanging", "Treffer mit losen Kanten ablehnen"),
    Injective => ("Each variable matches a different element", "Jede Variable trifft ein anderes Element"),
    StepLimitField => ("Step limit", "Schrittlimit"),
    ElementLimitField => ("Size limit", "Größenlimit"),
    MatchLimitField => ("Match limit", "Trefferlimit"),
    TimesField => ("Repetitions (empty: until nothing changes)", "Wiederholungen (leer: bis sich nichts ändert)"),
    Parameters => ("Parameters", "Parameter"),
    NoParameters => ("The rule has no parameters.", "Die Regel hat keine Parameter."),
    NewParameter => ("Add parameter", "Parameter hinzufügen"),
    RemoveParameter => ("Remove parameter", "Parameter entfernen"),
    TextValue => ("text", "Text"),
    NumberValue => ("number", "Zahl"),
    ExactNumber => ("Exact value", "Exakter Wert"),
    SwitchValue => ("switch", "Schalter"),
    AddNode => ("Add rule node", "Regelknoten hinzufügen"),
    Selection => ("Selection", "Auswahl"),
    SeveralSelected => ("{0} elements are selected. Select a single one to see its details.", "{0} Elemente sind ausgewählt. Wähle ein einzelnes, um seine Einzelheiten zu sehen."),
    SelectPrompt => ("Select a rule element, a graph element or a match.", "Wähle ein Regelelement, ein Graphelement oder einen Treffer."),
    NodeKinds => ("Node kinds", "Knotenarten"),
    EdgeKinds => ("Edge kinds", "Kantenarten"),
    RuleFromSelection => ("Create rule from selection", "Regel aus Auswahl erzeugen"),
    SelectionEmpty => ("Select nodes of the graph first.", "Wähle zuerst Knoten des Graphen."),
    AddConnected => ("Add connected node", "Verbundenen Knoten hinzufügen"),
    ConnectSelected => ("Connect selected nodes", "Ausgewählte Knoten verbinden"),
    Examples => ("Example", "Beispiel"),
    NameTaken => ("That name is already used or is not a plain name.", "Dieser Name ist schon vergeben oder kein einfacher Name."),
    EdgeImpossible => ("These two ends cannot be connected.", "Diese beiden Enden lassen sich nicht verbinden."),
    WholeNumber => ("Enter a whole number greater than zero.", "Eine ganze Zahl größer als null eingeben."),
    DiagnosticParameter => ("The rule uses the parameter ${0}, which does not exist.", "Die Regel verwendet den Parameter ${0}, den es nicht gibt."),
    Unsupported => ("This gesture is not available on rule canvases.", "Diese Geste ist auf Regelflächen nicht verfügbar."),
    DiagnosticDuplicate => ("{0} is used twice.", "{0} ist doppelt vergeben."),
    DiagnosticUnknown => ("{0} refers to something that does not exist.", "{0} verweist auf etwas, das es nicht gibt."),
    DiagnosticNumber => ("{0} holds a number that is not finite.", "{0} enthält eine nicht endliche Zahl."),
    DiagnosticUnbound => ("{0} is used but has no value.", "{0} wird benutzt, hat aber keinen Wert."),
    DiagnosticDeleted => ("{0} is deleted and cannot be assigned.", "{0} wird gelöscht und kann keine Werte erhalten."),
    DiagnosticReadOnly => ("{0}: id and kind cannot be assigned.", "{0}: id und kind lassen sich nicht zuweisen."),
    DiagnosticKindMissing => ("{0} will be created without a kind.", "{0} wird ohne Art erzeugt."),
    DiagnosticEnsure => ("{0} may reuse any element.", "{0} kann ein beliebiges Element wiederverwenden."),
    DiagnosticExpression => ("{0}: the expression is not finished or cannot be read.", "{0}: Der Ausdruck ist unfertig oder nicht lesbar."),
    DiagnosticFieldValue => ("{0}: the rule wrote a value that position, size or name cannot hold; the field was left as it was.", "{0}: Die Regel schrieb einen Wert, den Position, Größe oder Name nicht annehmen; das Feld blieb unverändert."),
    DiagnosticUnknownProperty => ("{0}: no element of this kind has a property that is read here; check the spelling.", "{0}: Kein Element dieser Art hat eine hier gelesene Eigenschaft; prüfe die Schreibweise."),
    DiagnosticSelected => ("The selected match no longer exists.", "Den ausgewählten Treffer gibt es nicht mehr."),
    PartialMark => ("part of the largest partial match", "Teil des größten Teiltreffers"),
    MissNoCandidate => ("Nothing in the graph can be {0}.", "Nichts im Graphen kann {0} sein."),
    MissKind => ("The graph has nothing of the kind {0} asks for.", "Im Graphen gibt es nichts von der Art, die {0} verlangt."),
    MissPort => ("No candidate for {0} has the ports it asks for.", "Kein Kandidat für {0} hat die verlangten Anschlüsse."),
    MissConnection => ("No candidate for {0} is connected the way the rule demands.", "Kein Kandidat für {0} ist so verbunden, wie die Regel es verlangt."),
    MissInjective => ("{0} would need an element that another variable already holds.", "{0} bräuchte ein Element, das schon eine andere Variable belegt."),
    MissCondition => ("The pattern is found, but the condition rejects every candidate.", "Das Muster wird gefunden, aber die Bedingung lehnt jeden Kandidaten ab."),
    MissForbidden => ("The pattern is found, but the forbidden pattern {0} rejects every candidate.", "Das Muster wird gefunden, aber das verbotene Muster {0} lehnt jeden Kandidaten ab."),
    MissInadmissible => ("The pattern is found, but the connections it would create are not allowed in this graph.", "Das Muster wird gefunden, aber die entstehenden Verbindungen sind in diesem Graphen nicht erlaubt."),
    MissDangling => ("The pattern is found, but deleting would leave edges hanging.", "Das Muster wird gefunden, aber das Löschen würde lose Kanten hinterlassen."),
}

impl Message {
    /// 🌐️ The sentence in `locale`.
    pub const fn text(self, locale: Locale) -> &'static str {
        let (english, german) = self.pair();
        match locale {
            Locale::En => english,
            Locale::De => german,
        }
    }

    /// 🧩️ The sentence with its placeholders filled.
    pub fn fill(self, locale: Locale, values: &[&str]) -> String {
        values.iter().enumerate().fold(self.text(locale).to_owned(), |text, (index, value)| text.replace(&format!("{{{index}}}"), value))
    }

    /// 🏷️ The sentence as a manifest label.
    pub fn label(self) -> LocalizedLabel {
        let (english, german) = self.pair();
        LocalizedLabel::native(english, german)
    }

    /// 🚫️ The fault code under which the shell finds the translated sentence of a refused gesture.
    pub fn refusal_code(self) -> &'static str {
        REFUSALS.iter().find(|(message, _)| *message == self).map_or("trinity.rewriting.gesture-refused", |(_, code)| code)
    }
}

/// 🚫️ The sentences that refuse a gesture, by fault code.
pub const REFUSALS: &[(Message, &str)] = &[
    (Message::Unsupported, "trinity.rewriting.gesture-refused"),
    (Message::ApplyNeedsConfirmation, "trinity.rewriting.apply-needs-confirmation"),
    (Message::ApplyNotReady, "trinity.rewriting.apply-not-ready"),
    (Message::ApplyChangesNothing, "trinity.rewriting.apply-changes-nothing"),
    (Message::ApplyTooLarge, "trinity.rewriting.apply-too-large"),
    (Message::EdgeImpossible, "trinity.rewriting.edge-impossible"),
    (Message::NameTaken, "trinity.rewriting.name-taken"),
    (Message::SelectionEmpty, "trinity.rewriting.selection-empty"),
    (Message::WholeNumber, "trinity.rewriting.whole-number-required"),
];
