/** 🏷️ Localized notices: history and framework fault notice labels and the lookup that answers a code in both languages.
 *
 * 🧱️ Child module of `🎠️kernel`; importers import this module directly, and the kernel package entry {@link ../📦️packages/🟦️typescript/🟦️.ts} lists its public names.
 */

import type { ShellLocale, ShellTerminology } from "@semio-tech/framework-manifest/generated/ui-axes";
import { CARRIER_FAULT_CODES, carriedRefusalIdentifier, faultNoticeText, fillFaultNotice, INTERNAL_FAULT_NOTICE_SUFFIX, refusalNoticeCode, type FaultNoticeDefinition } from "../../🛂️manifest/🟦️.ts";

// #region 🎠️Kernel
//#region InvocationResponse
/** 📢️ Framework-owned EN/DE notices of the store refusals a history-lane dispatch answers outside a history-edit session,
 * mirrored from Rust `HISTORY_NOTICE_LABELS`; `{n}` is the edit count a refusal names. */
export const HISTORY_NOTICE_LABELS = [
  { code: "toolTransaction.open", en: "A tool is still recording — finish or cancel it first.", de: "Ein Werkzeug zeichnet noch auf — zuerst abschließen oder abbrechen." },
  { code: "toolTransaction.unknown", en: "The tool's recording has already ended.", de: "Die Aufzeichnung des Werkzeugs ist bereits beendet." },
  { code: "history.full", en: "This document's history is full ({n} edits). This change was not made; saving and exporting still work.", de: "Der Verlauf dieses Dokuments ist voll ({n} Bearbeitungen). Diese Änderung wurde nicht vorgenommen; Speichern und Exportieren funktionieren weiterhin." },
  { code: "history.nearly-full", en: "This document's history is {n} % full. At 100 % no further changes are recorded; save or export your work.", de: "Der Verlauf dieses Dokuments ist zu {n} % voll. Bei 100 % werden keine weiteren Änderungen aufgezeichnet; speichere oder exportiere deine Arbeit." },
  { code: "history.read-only", en: "This document holds more history than can be edited here. It is open read-only: you can view, save and export it.", de: "Dieses Dokument hat mehr Verlauf, als hier bearbeitet werden kann. Es ist schreibgeschützt geöffnet: du kannst es ansehen, speichern und exportieren." },
  { code: "history.peer-full", en: "Someone else's change does not fit because this document's history is full. It is not shown here, so this view may be out of date; their copy still holds it.", de: "Eine Änderung von jemand anderem passt nicht mehr, weil der Verlauf dieses Dokuments voll ist. Sie wird hier nicht angezeigt, diese Ansicht ist daher möglicherweise veraltet; bei der anderen Person ist sie noch vorhanden." },
  { code: "history.hub-full", en: "The shared document's history is full. Your change was not accepted and has been taken back.", de: "Der Verlauf des geteilten Dokuments ist voll. Deine Änderung wurde nicht angenommen und zurückgenommen." },
  { code: "history.edit-not-applied", en: "The edit was recorded, but the document does not show it.", de: "Die Änderung wurde gespeichert, aber das Dokument zeigt sie nicht." },
  { code: "history.redo-not-shown", en: "This change is not part of the checked-out checkpoint. Switch to its line to redo it.", de: "Diese Änderung gehört nicht zum ausgecheckten Prüfpunkt. Zum Wiederholen zur zugehörigen Linie wechseln." },
  { code: "history.replaying", en: "History is still replaying — wait for it or cancel it first.", de: "Der Verlauf wird noch neu angewendet — abwarten oder zuerst abbrechen." },
  { code: "document.loading", en: "The document is still loading — wait for it or cancel it first.", de: "Das Dokument wird noch geladen — abwarten oder zuerst abbrechen." },
  { code: "pure.history-unavailable", en: "This is a head-only evaluation without history — open the document in a live instance to use its history.", de: "Dies ist eine Auswertung nur des aktuellen Stands ohne Verlauf — für den Verlauf das Dokument in einer laufenden Instanz öffnen." },
  { code: "history.step-blocked", en: "Later mutations would end with errors — fix or withdraw them first.", de: "Spätere Mutationen würden mit Fehlern enden — zuerst beheben oder zurückziehen." },
  { code: "history.unit-spans-documents", en: "This step also changed other documents, so it cannot be withdrawn on its own yet.", de: "Dieser Schritt hat auch andere Dokumente geändert und lässt sich daher noch nicht einzeln zurückziehen." },
  { code: "history.ledger-not-replayable", en: "This document's history does not replay without errors yet — fix or withdraw the mutations that end with errors, then check in again.", de: "Der Verlauf dieses Dokuments lässt sich noch nicht fehlerfrei neu anwenden — die Mutationen mit Fehlern beheben oder zurückziehen, dann erneut einchecken." },
  { code: "history.checkout-waits-for-replay", en: "Checkout waits for the running history replay to finish — try again in a moment.", de: "Der Checkout wartet, bis der laufende Verlaufsabgleich beendet ist — gleich erneut versuchen." },
  { code: "history.checkout-waits-for-transaction", en: "Checkout waits for the running tool to finish recording — try again in a moment.", de: "Der Checkout wartet, bis das laufende Werkzeug die Aufzeichnung beendet hat — gleich erneut versuchen." },
  { code: "history.checkout-waits-for-writer", en: "Checkout waits for the running analysis to finish — try again in a moment.", de: "Der Checkout wartet, bis die laufende Analyse beendet ist — gleich erneut versuchen." },
  { code: "history.checkout-unchanged", en: "The document already shows this checkpoint — there is nothing to check out.", de: "Das Dokument zeigt diesen Checkpoint bereits — es gibt nichts auszuchecken." },
  { code: "history.nothing-to-commit", en: "There is nothing to commit — make an edit first.", de: "Es gibt nichts festzuschreiben — zuerst etwas ändern." },
  { code: "history.nothing-to-undo", en: "There is nothing to undo.", de: "Es gibt nichts rückgängig zu machen." },
  { code: "history.undo-of-another-author", en: "Nothing of yours is left to undo: another author made the remaining changes, and only that author can undo them.", de: "Nichts Eigenes mehr rückgängig zu machen: Die übrigen Änderungen stammen von einem anderen Autor und lassen sich nur von diesem rückgängig machen." },
  { code: "history.nothing-to-redo", en: "There is nothing of yours to redo.", de: "Es gibt nichts Eigenes zu wiederholen." },
] as const;

/** 🔔️ The `{en, de}` notice of a history-lane refusal `code`; `undefined` for any other code. */
export function historyNotice(code: string): Readonly<{ en: string; de: string }> | undefined {
  const row = HISTORY_NOTICE_LABELS.find((notice) => notice.code === code);
  return row === undefined ? undefined : { en: row.en, de: row.de };
}

/** 🏢️ Framework-owned EN/DE notices of the refusal codes any app raises under a framework namespace (`app.command.*`,
 * `mutation.*`, design §20.12), mirrored from Rust `FRAMEWORK_FAULT_NOTICE_LABELS`; told with the fault's own severity. */
export const FRAMEWORK_FAULT_NOTICE_LABELS = [
  { code: "document.archive-full", en: "This document is full: saved, it could not be opened again. This change was not made; deleting layers, undo, saving and exporting still work.", de: "Dieses Dokument ist voll: gespeichert ließe es sich nicht mehr öffnen. Diese Änderung wurde nicht vorgenommen; Ebenen löschen, Rückgängig, Speichern und Exportieren gehen weiterhin." },
  { code: "app.command.unsupported", en: "This action is not available here.", de: "Diese Aktion ist hier nicht verfügbar." },
  { code: "app.command.invalid", en: "This action is not valid.", de: "Diese Aktion ist ungültig." },
  { code: "app.command.invalid-args", en: "The action's input is not valid.", de: "Die Eingabe der Aktion ist ungültig." },
  { code: "app.command.invalid-payload", en: "The action's data is not valid.", de: "Die Daten der Aktion sind ungültig." },
  { code: "app.command.targets-required", en: "Select at least one item first.", de: "Zuerst mindestens ein Element auswählen." },
  { code: "app.command.kind-unavailable", en: "This kind of item is not available.", de: "Diese Art von Element ist nicht verfügbar." },
  { code: "app.command.target-in-use", en: "The item is still in use.", de: "Das Element wird noch verwendet." },
  { code: "app.command.tool-mismatch", en: "This action does not belong to the active tool.", de: "Diese Aktion gehört nicht zum aktiven Werkzeug." },
  { code: "toolTransaction.closed", en: "The tool's recording had already ended — this step was not recorded.", de: "Die Aufzeichnung des Werkzeugs war bereits beendet — dieser Schritt wurde nicht aufgezeichnet." },
  { code: "toolTransaction.unclosed", en: "The tool stopped without finishing its recording — this step was not recorded.", de: "Das Werkzeug hat angehalten, ohne seine Aufzeichnung abzuschließen — dieser Schritt wurde nicht aufgezeichnet." },
  { code: "toolTransaction.slot-poisoned", en: "The tool could not continue this gesture — release and try again.", de: "Das Werkzeug konnte diese Geste nicht fortsetzen — loslassen und erneut versuchen." },
  { code: "mutation.target-missing", en: "The target no longer exists.", de: "Das Ziel existiert nicht mehr." },
  { code: "mutation.target-mismatch", en: "The change does not fit the target's current state.", de: "Die Änderung passt nicht zum aktuellen Zustand des Ziels." },
  { code: "mutation.target-referenced", en: "The item is still used by other items — change or remove those first.", de: "Das Element wird noch von anderen Elementen verwendet — diese zuerst ändern oder entfernen." },
  { code: "mutation.invariant", en: "Nothing was changed: this edit would make the document invalid.", de: "Nichts wurde geändert: Diese Bearbeitung würde das Dokument ungültig machen." },
  { code: "mutation.too-large", en: "This change is too large to record at once — split it into smaller steps.", de: "Diese Änderung ist zu groß, um sie auf einmal aufzuzeichnen — in kleinere Schritte aufteilen." },
  { code: "sync.edit-too-large", en: "This change is too large to sync and was not applied.", de: "Diese Änderung ist zu gross für die Synchronisierung und wurde nicht übernommen." },
  { code: "mutation.no-op", en: "Nothing changed: the document already looks like this.", de: "Nichts geändert: Das Dokument sieht bereits so aus." },
  { code: "mutation.partial", en: "Some of the named items are not in this document and were skipped.", de: "Einige der genannten Elemente fehlen in diesem Dokument und wurden übersprungen." },
  { code: "mutation.duplicate-id", en: "This id is already in use.", de: "Diese Kennung ist bereits vergeben." },
  { code: "mutation.cascade", en: "Related items were removed along with it.", de: "Zugehörige Elemente wurden mit entfernt." },
  { code: "mutation.limit", en: "Nothing was changed: this would exceed a size limit of the document.", de: "Nichts wurde geändert: Das würde eine Größenbegrenzung des Dokuments überschreiten." },
  { code: "mutation.closed", en: "The form is closed and takes no more responses.", de: "Das Formular ist geschlossen und nimmt keine Antworten mehr an." },
  { code: "plugin.media.schema-mismatch", en: "This input is a {found} document, but only {expected} documents can be loaded here.", de: "Diese Eingabe ist ein {found}-Dokument, hier lassen sich aber nur {expected}-Dokumente laden." },
  { code: "plugin.channel-mismatch", en: "This plugin was built for app channel {guest}, but this app speaks app channel {host} — rebuild the plugin.", de: "Dieses Plugin wurde für App-Kanal {guest} gebaut, diese App spricht aber App-Kanal {host} — Plugin neu bauen." },
  { code: "plugin.original-stock-exhausted", en: "This app has used up its work budget and could not renew it — cancel its running tasks and try again, or reopen the app.", de: "Diese App hat ihr Arbeitsbudget aufgebraucht und konnte es nicht erneuern — laufende Aufgaben abbrechen und erneut versuchen oder die App neu öffnen." },
  { code: "history-filter.unknown", en: "This history filter is not known — choose one the history panel offers.", de: "Dieser Verlaufsfilter ist unbekannt — einen im Verlaufsbereich angebotenen wählen." },
  { code: "window-transient.window-required", en: "This needs an open window — focus a window first.", de: "Dafür wird ein offenes Fenster benötigt — zuerst ein Fenster fokussieren." },
  { code: "window-transient.window-stale", en: "The window is no longer open.", de: "Das Fenster ist nicht mehr geöffnet." },
  { code: "window-transient.kind-unknown", en: "This window cannot hold this state — use a window of the matching kind.", de: "Dieses Fenster kann diesen Zustand nicht halten — ein Fenster der passenden Art verwenden." },
  { code: "timeTravel.member-owners", en: "A history edit could not finish closing a composed part — try again.", de: "Eine Verlaufsbearbeitung konnte einen zusammengesetzten Teil nicht fertig schließen — erneut versuchen." },
  { code: "timeTravel.snapshot-close", en: "The history view could not close its snapshot cleanly — try again.", de: "Die Verlaufsansicht konnte ihren Schnappschuss nicht sauber schließen — erneut versuchen." },
  { code: "timeTravel.snapshot-retirement", en: "The history view could not release its snapshot — try again.", de: "Die Verlaufsansicht konnte ihren Schnappschuss nicht freigeben — erneut versuchen." },
  { code: "timeTravel.unknown-action", en: "This history action is not known.", de: "Diese Verlaufsaktion ist unbekannt." },
  { code: "timeTravel.member-store-kind", en: "This part keeps its history differently and cannot be edited here.", de: "Dieser Teil führt seinen Verlauf anders und kann hier nicht bearbeitet werden." },
  { code: "timeTravel.preview-mismatch", en: "The history preview answered a different request — try again.", de: "Die Verlaufsvorschau hat auf eine andere Anfrage geantwortet — erneut versuchen." },
  { code: "toolRun.unknown-action", en: "This tool run action is not known.", de: "Diese Werkzeuglauf-Aktion ist unbekannt." },
  { code: "toolRun.tool-id", en: "Choose a tool before starting a run.", de: "Vor dem Start eines Laufs ein Werkzeug wählen." },
  { code: "toolRun.unknown-tool", en: "This tool cannot run step by step.", de: "Dieses Werkzeug kann nicht schrittweise laufen." },
  { code: "toolRun.busy", en: "A tool run is still active — finish or cancel it first.", de: "Ein Werkzeuglauf ist noch aktiv — ihn zuerst beenden oder abbrechen." },
  { code: "toolRun.tick-bytes", en: "A tool run step is too large to show.", de: "Ein Schritt des Werkzeuglaufs ist zu groß zum Anzeigen." },
  { code: "toolRun.tick-decode", en: "A tool run step could not be read.", de: "Ein Schritt des Werkzeuglaufs konnte nicht gelesen werden." },
  { code: "toolRun.trace-lane", en: "The tool run's progress could not be shown.", de: "Der Fortschritt des Werkzeuglaufs konnte nicht angezeigt werden." },
  { code: "toolRun.member-unavailable", en: "This tool run needs exactly one open part to work on.", de: "Dieser Werkzeuglauf braucht genau einen geöffneten Teil zum Bearbeiten." },
  { code: "toolRun.member-gone", en: "The part this tool run edits is no longer there.", de: "Der Teil, den dieser Werkzeuglauf bearbeitet, ist nicht mehr vorhanden." },
  { code: "toolRun.member-store-kind", en: "This part keeps its history differently and cannot run this tool.", de: "Dieser Teil führt seinen Verlauf anders und kann dieses Werkzeug nicht ausführen." },
  { code: "toolRun.member-base-lost", en: "The tool run lost the state it started from — start it again.", de: "Der Werkzeuglauf hat seinen Ausgangszustand verloren — ihn erneut starten." },
  { code: "toolRun.job-close", en: "The tool run could not close cleanly — try again.", de: "Der Werkzeuglauf konnte nicht sauber beendet werden — erneut versuchen." },
  { code: "toolRun.snapshot-close", en: "The tool run could not close its snapshot cleanly — try again.", de: "Der Werkzeuglauf konnte seinen Schnappschuss nicht sauber schließen — erneut versuchen." },
  { code: "toolRun.snapshot-retirement", en: "The tool run could not release its snapshot — try again.", de: "Der Werkzeuglauf konnte seinen Schnappschuss nicht freigeben — erneut versuchen." },
  { code: "toolRun.publication-close", en: "The tool run could not finish publishing its result — try again.", de: "Der Werkzeuglauf konnte sein Ergebnis nicht fertig veröffentlichen — erneut versuchen." },
  { code: "toolRun.publication-handoff", en: "The tool run lost track of its result — try again.", de: "Der Werkzeuglauf hat den Überblick über sein Ergebnis verloren — erneut versuchen." },
  { code: "toolRun.publication-retirement", en: "The tool run could not release its result — try again.", de: "Der Werkzeuglauf konnte sein Ergebnis nicht freigeben — erneut versuchen." },
  { code: "toolTransaction.shape", en: "This tool change does not have the shape its tool declares.", de: "Diese Werkzeugänderung hat nicht die Form, die ihr Werkzeug angibt." },
  { code: "transaction.instance-busy", en: "Another linked change is still pending — wait for it to finish.", de: "Eine andere verknüpfte Änderung steht noch aus — warten, bis sie abgeschlossen ist." },
  { code: "transaction.member-rejected", en: "One part refused the linked change.", de: "Ein Teil hat die verknüpfte Änderung abgelehnt." },
  { code: "transaction.unknown-mutation", en: "A linked change holds an edit this part does not know.", de: "Eine verknüpfte Änderung enthält eine Bearbeitung, die dieser Teil nicht kennt." },
  { code: "transaction.generation-mismatch", en: "The part changed while the linked change was prepared — try again.", de: "Der Teil hat sich geändert, während die verknüpfte Änderung vorbereitet wurde — erneut versuchen." },
  { code: "transaction.commit-failed", en: "A linked change could not be completed in every part.", de: "Eine verknüpfte Änderung konnte nicht in allen Teilen abgeschlossen werden." },
  { code: "transaction.child-groups-malformed", en: "A linked change to the parts could not be read.", de: "Eine verknüpfte Änderung der Teile konnte nicht gelesen werden." },
  { code: "transaction.rollback-unknown", en: "There is no pending linked change to roll back.", de: "Es gibt keine ausstehende verknüpfte Änderung zum Zurücknehmen." },
  { code: "transaction.undo-foreign-tail", en: "The latest step of this part belongs to another change — undo that first.", de: "Der letzte Schritt dieses Teils gehört zu einer anderen Änderung — diese zuerst rückgängig machen." },
  { code: "transaction.redo-foreign-tail", en: "The next redo step of this part belongs to another change.", de: "Der nächste Wiederherstellungsschritt dieses Teils gehört zu einer anderen Änderung." },
  { code: "transaction.undo-failed", en: "This linked change could not be undone.", de: "Diese verknüpfte Änderung konnte nicht rückgängig gemacht werden." },
  { code: "transaction.redo-failed", en: "This linked change could not be redone.", de: "Diese verknüpfte Änderung konnte nicht wiederhergestellt werden." },
  { code: "transaction.group-history-dialect", en: "This composed document's type does not allow this history step.", de: "Der Typ dieses zusammengesetzten Dokuments erlaubt diesen Verlaufsschritt nicht." },
  { code: "transaction.group-history-root", en: "This history step would move a part it may not move.", de: "Dieser Verlaufsschritt würde einen Teil verschieben, den er nicht verschieben darf." },
  { code: "transaction.group-history-tail", en: "This change is no longer the latest step of any part.", de: "Diese Änderung ist bei keinem Teil mehr der letzte Schritt." },
  { code: "interactive-job.cancelled", en: "The action was cancelled.", de: "Die Aktion wurde abgebrochen." },
  { code: "interactive-job.cancellation-already-finished", en: "This operation has already finished, so it can no longer be cancelled.", de: "Dieser Vorgang ist bereits abgeschlossen und lässt sich nicht mehr abbrechen." },
  { code: "interactive-job.tool-completion-busy", en: "The tool is still finishing — try again in a moment.", de: "Das Werkzeug wird noch abgeschlossen — gleich erneut versuchen." },
  { code: "interactive-job.maintenance-tool-authority", en: "A running tool changed during upkeep — try again.", de: "Ein laufendes Werkzeug hat sich während der Wartung geändert — erneut versuchen." },
  { code: "interactive-job.tool-document-retirement-invariant", en: "The tool could not release its document cleanly — try again.", de: "Das Werkzeug konnte sein Dokument nicht sauber freigeben — erneut versuchen." },
  { code: "interactive-job.publication-authority-missing", en: "This command publishes its result in a way this app does not support.", de: "Dieser Befehl veröffentlicht sein Ergebnis auf eine Weise, die diese App nicht unterstützt." },
  { code: "interactive-job.missing-owned-reducer", en: "This command has no editing step of its own in this app.", de: "Dieser Befehl hat in dieser App keinen eigenen Bearbeitungsschritt." },
  { code: "interactive-job.missing-factory", en: "This command is not registered as a tool of this app.", de: "Dieser Befehl ist nicht als Werkzeug dieser App registriert." },
  { code: "interactive-job.incomplete-operation-authority", en: "This command lacks a complete prepare, edit and commit path.", de: "Diesem Befehl fehlt ein vollständiger Ablauf aus Vorbereiten, Bearbeiten und Übernehmen." },
  { code: "interactive-job.catalog-controller", en: "This app's tools are registered to a different controller.", de: "Die Werkzeuge dieser App sind bei einer anderen Steuerung registriert." },
  { code: "interactive-job.catalog-authority", en: "A tool of this app is registered without its full authority.", de: "Ein Werkzeug dieser App ist ohne seine vollständige Berechtigung registriert." },
  { code: "interactive-job.catalog-incomplete", en: "A command of this app lacks its registered editing step.", de: "Einem Befehl dieser App fehlt sein registrierter Bearbeitungsschritt." },
  { code: "interactive-job.child-emission-retirement-refused", en: "A change to a part could not be released cleanly — try again.", de: "Eine Änderung an einem Teil konnte nicht sauber freigegeben werden — erneut versuchen." },
  { code: "interactive-job.task-resume-command", en: "A background task answered with an action this app does not know.", de: "Eine Hintergrundaufgabe hat mit einer Aktion geantwortet, die diese App nicht kennt." },
  { code: "interactive-job.task-resume-queue", en: "Too many background-task results are waiting to be applied — try again in a moment.", de: "Zu viele Ergebnisse von Hintergrundaufgaben warten auf ihre Anwendung — gleich erneut versuchen." },
  { code: "interactive-job.task-resume-delivery", en: "The result of a background task could not be applied.", de: "Das Ergebnis einer Hintergrundaufgabe konnte nicht angewendet werden." },
  { code: "interactive-job.admission-capacity", en: "Too many operations are running at once — try again in a moment.", de: "Es laufen zu viele Vorgänge gleichzeitig — gleich erneut versuchen." },
  { code: "interactive-job.publication-stalled", en: "The result of an operation could not be shown in time — try again.", de: "Das Ergebnis eines Vorgangs ließ sich nicht rechtzeitig anzeigen — erneut versuchen." },
  { code: "interactive-job.partially-applied", en: "Only part of this action was applied because the document changed — check the result.", de: "Weil sich das Dokument geändert hat, wurde diese Aktion nur teilweise angewendet — bitte das Ergebnis prüfen." },
  { code: "interactive-job.stale", en: "The document changed while this action was being applied — try again.", de: "Das Dokument hat sich beim Anwenden dieser Aktion geändert — erneut versuchen." },
  { code: "interactive-job.media-output-limit", en: "The exported file is too large.", de: "Die exportierte Datei ist zu groß." },
  { code: "artifact-envelope.ingress-saturated", en: "Too many documents are being processed at once — try again in a moment.", de: "Es werden zu viele Dokumente gleichzeitig verarbeitet — gleich erneut versuchen." },
  { code: "artifact-envelope.stale-publication", en: "The document changed before its result could be shown — try again.", de: "Das Dokument hat sich geändert, bevor sein Ergebnis angezeigt werden konnte — erneut versuchen." },
  { code: "plugin.document-load.unavailable", en: "This app cannot load or save whole documents.", de: "Diese App kann keine ganzen Dokumente laden oder speichern." },
  { code: "plugin.document-load.too-many-members", en: "The document has {count} parts, but at most {maximum} can be loaded.", de: "Das Dokument hat {count} Teile, es lassen sich aber höchstens {maximum} laden." },
  { code: "plugin.document-load.too-large", en: "The document is {bytes} bytes large, but at most {maximum} bytes can be loaded.", de: "Das Dokument ist {bytes} Bytes groß, es lassen sich aber höchstens {maximum} Bytes laden." },
  { code: "plugin.document-load.member-too-large", en: "Part {ordinal} of the document is {bytes} bytes large, but at most {maximum} bytes per part can be loaded.", de: "Teil {ordinal} des Dokuments ist {bytes} Bytes groß, es lassen sich aber höchstens {maximum} Bytes pro Teil laden." },
  { code: "plugin.document-load.busy", en: "Another document is still loading. Try again when it has finished.", de: "Ein anderes Dokument wird noch geladen. Versuche es erneut, sobald es fertig ist." },
  { code: "plugin.document-load.incomplete", en: "The document is incomplete: its content or its history is missing.", de: "Das Dokument ist unvollständig: Inhalt oder Verlauf fehlt." },
  { code: "plugin.document-load.member-invalid", en: "Part {ordinal} of the document is damaged, so the document was not loaded.", de: "Teil {ordinal} des Dokuments ist beschädigt, daher wurde das Dokument nicht geladen." },
  { code: "plugin.document-load.history-invalid", en: "The history of the document cannot be read, so the document was not loaded.", de: "Der Verlauf des Dokuments lässt sich nicht lesen, daher wurde das Dokument nicht geladen." },
  { code: "plugin.document-load.other-document", en: "This is another document, so it cannot be merged into the open one.", de: "Das ist ein anderes Dokument, es lässt sich nicht mit dem geöffneten zusammenführen." },
  { code: "plugin.document-load.members-differ", en: "Parts of this document changed elsewhere, so it is loaded again instead of merged.", de: "Teile dieses Dokuments wurden anderswo geändert, daher wird es neu geladen statt zusammengeführt." },
  { code: "plugin.document-load.operation-unknown", en: "This load is no longer running.", de: "Dieser Ladevorgang läuft nicht mehr." },
  { code: "plugin.document-load.changed", en: "The document changed while it was being saved. Try again.", de: "Das Dokument hat sich beim Speichern geändert. Versuche es erneut." },
  { code: "plugin.document-load.failed", en: "The document could not be loaded. The previous document is unchanged.", de: "Das Dokument konnte nicht geladen werden. Das vorherige Dokument ist unverändert." },
  { code: "artifact-envelope.stale-handle", en: "The document changed while it was being prepared. Try again.", de: "Das Dokument hat sich während der Vorbereitung geändert. Versuche es erneut." },
  { code: "artifact-envelope.load-stale-handle", en: "The document changed while it was being loaded. Try again.", de: "Das Dokument hat sich während des Ladens geändert. Versuche es erneut." },
  { code: "artifact-store.replacement-stale-handle", en: "The document changed while it was being replaced. Try again.", de: "Das Dokument hat sich während des Ersetzens geändert. Versuche es erneut." },
  { code: "window-config.owner", en: "This window's settings belong to another window and were not loaded.", de: "Die Einstellungen dieses Fensters gehören zu einem anderen Fenster und wurden nicht geladen." },
  { code: "window-config.load-retirement", en: "This window's settings could not be replaced. The previous settings are unchanged.", de: "Die Einstellungen dieses Fensters ließen sich nicht ersetzen. Die bisherigen Einstellungen sind unverändert." },
  { code: "interaction.domain-undeclared", en: "This window does not offer the selection domain \"{domain}\".", de: "Dieses Fenster bietet die Auswahldomäne \"{domain}\" nicht an." },
  { code: "interaction.granularity-undeclared", en: "The selection domain does not offer the granularity \"{granularity}\".", de: "Die Auswahldomäne bietet die Granularität \"{granularity}\" nicht an." },
  { code: "interaction.mode-undeclared", en: "The selection domain does not offer the selection mode \"{mode}\".", de: "Die Auswahldomäne bietet den Auswahlmodus \"{mode}\" nicht an." },
  { code: "interaction.window-without-selection", en: "This window has no selection.", de: "Dieses Fenster hat keine Auswahl." },
  { code: "file-import.envelope", en: "This file is too large to open here, or it arrived damaged. Pick it again.", de: "Diese Datei ist zu groß, um sie hier zu öffnen, oder sie ist beschädigt angekommen. Wähle sie erneut aus." },
  { code: "file-import.chunk", en: "One part of this file is too large to transfer. Pick the file again.", de: "Ein Teil dieser Datei ist zu groß für die Übertragung. Wähle die Datei erneut aus." },
  { code: "file-import.size", en: "This file is too large to import: about {offered} KiB are transferred and at most {maximum} KiB are taken, because the whole file has to arrive as one request. Pick a smaller file, or export less into it.", de: "Diese Datei ist zu groß für den Import: etwa {offered} KiB werden übertragen und höchstens {maximum} KiB angenommen, weil die ganze Datei als eine Anfrage ankommen muss. Wähle eine kleinere Datei oder exportiere weniger hinein." },
  { code: "file-import.gap", en: "A part of this file arrived out of order. Pick the file again.", de: "Ein Teil dieser Datei ist in falscher Reihenfolge angekommen. Wähle die Datei erneut aus." },
  { code: "file-import.failed", en: "The file could not be imported. Check that it opens in the program that wrote it, then pick it again.", de: "Die Datei konnte nicht importiert werden. Prüfe, ob sie sich im erzeugenden Programm öffnen lässt, und wähle sie erneut aus." },
  { code: "file-import.refused", en: "The file was not imported: {detail}", de: "Die Datei wurde nicht importiert: {detail}" },
  { code: "file-import.nothing", en: "The file holds nothing to import. Pick a file with content of the expected kind.", de: "Die Datei enthält nichts zum Importieren. Wähle eine Datei mit Inhalt der erwarteten Art." },
  { code: "file-import.arguments", en: "The import was asked for with input that is not valid. Start the import again.", de: "Der Import wurde mit ungültigen Angaben angefordert. Starte den Import erneut." },
  { code: "clipboard.copy.failed", en: "The selection could not be copied or cut. Check the selection and try again.", de: "Die Auswahl konnte nicht kopiert oder ausgeschnitten werden. Prüfe die Auswahl und versuche es erneut." },
  { code: "clipboard.copy.empty-selection", en: "Nothing is selected to copy or cut. Select something first.", de: "Es ist nichts zum Kopieren oder Ausschneiden ausgewählt. Wähle zuerst etwas aus." },
  { code: "clipboard.paste.empty", en: "The clipboard holds nothing this app can paste. Copy something here first.", de: "Die Zwischenablage enthält nichts, das diese App einfügen kann. Kopiere zuerst etwas." },
  { code: "clipboard.paste.incompatible", en: "The clipboard holds something this app cannot paste. Copy from this app or a compatible one.", de: "Die Zwischenablage enthält etwas, das diese App nicht einfügen kann. Kopiere aus dieser oder einer kompatiblen App." },
  { code: "clipboard.paste.unreadable", en: "The clipboard content could not be read as a paste here. Copy it again.", de: "Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut." },
  { code: "plugin.command-wire-exceeds-maximum", en: "This is too large to send as one request. Work on fewer items at once or use a smaller file.", de: "Das ist zu groß für eine einzelne Anfrage. Bearbeite weniger Elemente auf einmal oder wähle eine kleinere Datei." },
  { code: "app.history.nothing-to-undo", en: "There is nothing of yours to undo.", de: "Es gibt nichts Eigenes rückgängig zu machen." },
  { code: "app.history.nothing-to-redo", en: "There is nothing of yours to redo.", de: "Es gibt nichts Eigenes zu wiederholen." },
  { code: "app.history.foreign-step", en: "Someone else made this step, and only they can undo or redo it.", de: "Diesen Schritt hat jemand anderes gemacht; nur diese Person kann ihn rückgängig machen oder wiederholen." },
] as const;

/** 🪧️ The `{en, de}` notice of a framework-namespace refusal `code`; `undefined` for any other code. */
export function frameworkFaultNotice(code: string): Readonly<{ en: string; de: string }> | undefined {
  const row = FRAMEWORK_FAULT_NOTICE_LABELS.find((notice) => notice.code === code);
  return row === undefined ? undefined : { en: row.en, de: row.de };
}

/** 📣️ The notice a refused dispatch earns (design §20.12) — TS twin of Rust `kernel::fault_notice`: the fault's own code, each
 * cause's, then the identifier a carrier fault's message holds — each also under its {@link refusalNoticeCode} — looked up in the
 * framework's tables ({@link HISTORY_NOTICE_LABELS}, {@link FRAMEWORK_FAULT_NOTICE_LABELS}) first and the refusing app's published
 * `faultNotices` second; a carrier fault none of them names takes the app's `.internal.invariant` notice. `{name}` placeholders are
 * filled from `fault.params` only. A fault worded in both languages by its app (`params.en`, `params.de`) is told in those words. `null` otherwise or when a placeholder has no value — the shell then shows its generic refusal. */
export function faultNotice(
  fault: Readonly<{ code: string; message?: string; causes?: readonly { readonly code?: string }[]; params?: Readonly<Record<string, string>> }>,
  notices: readonly FaultNoticeDefinition[],
  terminology: ShellTerminology,
  locale: ShellLocale,
): Readonly<{ code: string; text: string }> | null {
  if (fault.params?.en && fault.params.de) return { code: fault.code, text: fault.params[locale]! };
  const frameworkNotice = (candidate: string): Readonly<{ en: string; de: string }> | undefined => historyNotice(candidate) ?? frameworkFaultNotice(candidate);
  const declared = (candidate: string): boolean => frameworkNotice(candidate) !== undefined || notices.some((notice) => notice.code === candidate);
  const carrier = CARRIER_FAULT_CODES.includes(fault.code);
  const candidates = [fault.code, ...(fault.causes ?? []).map((cause) => cause.code), ...(carrier && fault.message !== undefined ? [carriedRefusalIdentifier(fault.message)] : [])];
  const named = candidates.filter((candidate): candidate is string => candidate !== undefined).map((candidate) => (declared(candidate) ? candidate : refusalNoticeCode(candidate))).find((candidate) => candidate !== null && declared(candidate));
  const code = named ?? (carrier ? notices.find((notice) => notice.code.endsWith(INTERNAL_FAULT_NOTICE_SUFFIX))?.code : undefined);
  if (code === undefined) return null;
  const framework = frameworkNotice(code);
  const text = framework === undefined ? faultNoticeText(notices, code, fault.params, terminology, locale) : fillFaultNotice(framework[locale], fault.params, locale);
  return text === null ? null : { code, text };
}
//#endregion InvocationResponse
// #endregion 🎠️Kernel
