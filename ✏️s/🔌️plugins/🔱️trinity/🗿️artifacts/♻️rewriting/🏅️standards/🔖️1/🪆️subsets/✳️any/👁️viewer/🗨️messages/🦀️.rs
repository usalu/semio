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
    DeleteOnRight => ("Delete: keep on the left, remove when applied", "Löschen: links behalten, beim Anwenden entfernen"),
    DeleteOnLeft => ("Delete from the rule", "Aus der Regel löschen"),
    AnyKind => ("any kind", "beliebige Art"),
    Kind => ("Kind", "Art"),
    Name => ("Name", "Name"),
    Role => ("Role", "Rolle"),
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
    EditExpression => ("Edit expression", "Ausdruck bearbeiten"),
    SaveExpression => ("Save expression", "Ausdruck speichern"),
    RevertExpression => ("Discard changes", "Änderungen verwerfen"),
    ExpressionAt => ("Cannot be read here: {0}", "Hier nicht lesbar: {0}"),
    Directed => ("Directed", "Gerichtet"),
    Ensure => ("Reuse an existing equal element", "Vorhandenes gleiches Element verwenden"),
    Match => ("Match", "Treffer"),
    MatchCount => ("Match {0} of {1}", "Treffer {0} von {1}"),
    AllMatches => ("{0} matches", "{0} Treffer"),
    NoMatch => ("No match. Change the rule or the graph.", "Kein Treffer. Ändere die Regel oder den Graphen."),
    PreviousMatch => ("Previous match", "Vorheriger Treffer"),
    NextMatch => ("Next match", "Nächster Treffer"),
    EveryMatch => ("Show all matches", "Alle Treffer zeigen"),
    Searching => ("Searching for matches…", "Treffer werden gesucht…"),
    Running => ("Rewriting… step {0}", "Umschreiben… Schritt {0}"),
    Outdated => ("Outdated: a newer result is being computed.", "Veraltet: ein neueres Ergebnis wird berechnet."),
    Converged => ("Finished after {0} steps.", "Nach {0} Schritten beendet."),
    Completed => ("Completed the requested {0} steps.", "Die verlangten {0} Schritte wurden ausgeführt."),
    StepLimit => ("Stopped at the step limit of {0}. Raise the limit or make the rule consume its match.", "Beim Schrittlimit von {0} angehalten. Erhöhe das Limit oder lass die Regel ihren Treffer verbrauchen."),
    SizeLimit => ("Stopped at the size limit of {0} elements. Raise the limit or make the rule grow less.", "Beim Größenlimit von {0} Elementen angehalten. Erhöhe das Limit oder lass die Regel weniger wachsen."),
    MatchLimit => ("More than {0} matches. Raise the match limit or narrow the rule.", "Mehr als {0} Treffer. Erhöhe das Trefferlimit oder enge die Regel ein."),
    Cycle => ("Cycle: from step {0} the graph repeats every {1} steps. Break the cycle with a condition or a forbidden pattern.", "Zyklus: ab Schritt {0} wiederholt sich der Graph alle {1} Schritte. Durchbrich ihn mit einer Bedingung oder einem verbotenen Muster."),
    Cancelled => ("Cancelled. The last valid graph is shown.", "Abgebrochen. Der letzte gültige Graph wird gezeigt."),
    Refused => ("Refused: {0} Fix the rule to continue.", "Abgelehnt: {0} Korrigiere die Regel, um fortzufahren."),
    Invalid => ("The rule cannot run: {0}", "Die Regel kann nicht ausgeführt werden: {0}"),
    Step => ("Step {0} of {1}", "Schritt {0} von {1}"),
    PreviousStep => ("Previous step", "Vorheriger Schritt"),
    NextStep => ("Next step", "Nächster Schritt"),
    LatestStep => ("Show result", "Ergebnis zeigen"),
    Cancel => ("Cancel preview", "Vorschau abbrechen"),
    Restart => ("Run again", "Erneut ausführen"),
    Apply => ("Apply to graph", "Auf Graph anwenden"),
    ApplyUnfinished => ("Apply unfinished result anyway", "Unfertiges Ergebnis trotzdem anwenden"),
    ApplyNeedsConfirmation => ("This run did not finish. Confirm to apply the last valid graph.", "Dieser Lauf wurde nicht fertig. Bestätige, um den letzten gültigen Graphen anzuwenden."),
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
    Parameters => ("Parameters", "Parameter"),
    NoParameters => ("The rule has no parameters.", "Die Regel hat keine Parameter."),
    NewParameter => ("Add parameter", "Parameter hinzufügen"),
    RemoveParameter => ("Remove parameter", "Parameter entfernen"),
    TextValue => ("text", "Text"),
    NumberValue => ("number", "Zahl"),
    SwitchValue => ("switch", "Schalter"),
    AddNode => ("Add rule node", "Regelknoten hinzufügen"),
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
}
