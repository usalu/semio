# 🧩️ Files that belong together leave together

English first, [Deutsch](#deutsch) below. Which changes belong together says the [hybrid model](📓️hybrid-model.md).

Holding and leaving together works on every machine. The compile in lines 5 to 7 is made only on the machines that the [switch](🧩️change-group/🛡️guard/🔣️.json) names in the mode `asked`.

1. **Use it** when a change touches two or more files that need each other: a function and its callers, a schema and its reader, a crate and its lock. A single file that stands alone needs nothing.
2. **Before** the first edit: `repo land change begin <file> <file> …`. Name new files too, before they exist. What was saved earlier has already left.
3. Edit as usual. Nobody else sees the named files until you publish.
4. One more file: `repo land change add <file>`, also before you edit it.
5. Finished: `repo land change publish`. A worker compiles what the files touch; if it passes, all files leave at once.
6. **Refused?** You are told the file and the reason, and nothing has left. Mend it and publish again.
7. **No worker free?** The set stays and is tried again by itself. Go on with other work, but leave these files alone: after an edit you have to publish again.
8. Changed your mind: `repo land change revert` puts the files back as they were at `begin` and keeps your text in a folder it names.
9. One open set per session, helpers of the same session included. `repo land change status` shows it. Deleted files are not held: delete after publishing.
10. `repo land change release --reason "…"` sends unchecked. Only when waiting does more harm than a broken build; the reason is recorded.

## Deutsch

Welche Änderungen zusammengehören, sagt das [Hybridmodell](📓️hybrid-model.md).

Zurückhalten und gemeinsam hinausgehen geht auf jedem Rechner. Übersetzt wird (Zeilen 5 bis 7) nur auf den Rechnern, die der [Schalter](🧩️change-group/🛡️guard/🔣️.json) im Modus `asked` nennt.

1. **Nutze es**, wenn eine Änderung zwei oder mehr Dateien betrifft, die einander brauchen: eine Funktion und ihre Aufrufer, ein Schema und sein Leser, ein Crate und seine Lock-Datei. Eine einzelne Datei, die für sich steht, braucht nichts.
2. **Vor** der ersten Änderung: `repo land change begin <Datei> <Datei> …`. Nenne auch neue Dateien, bevor es sie gibt. Was du vorher gespeichert hast, ist schon hinausgegangen.
3. Bearbeite wie gewohnt. Bis du veröffentlichst, sieht niemand sonst die genannten Dateien.
4. Noch eine Datei: `repo land change add <Datei>`, ebenfalls vor dem Bearbeiten.
5. Fertig: `repo land change publish`. Ein anderer Rechner übersetzt, was die Dateien berühren; gelingt es, gehen alle Dateien auf einmal hinaus.
6. **Abgelehnt?** Dir werden Datei und Grund genannt, und nichts ist hinausgegangen. Verbessere es und veröffentliche erneut.
7. **Kein Rechner frei?** Der Satz bleibt und wird von selbst erneut geprüft. Arbeite an anderem weiter, aber lass diese Dateien in Ruhe: Nach einer Bearbeitung musst du erneut veröffentlichen.
8. Anders überlegt: `repo land change revert` stellt die Dateien auf den Stand von `begin` zurück und hebt deinen Text in einem genannten Ordner auf.
9. Ein offener Satz je Sitzung, Helfer derselben Sitzung eingeschlossen. `repo land change status` zeigt ihn. Löschungen werden nicht zurückgehalten: Lösche erst nach dem Veröffentlichen.
10. `repo land change release --reason "…"` sendet ungeprüft. Nur wenn Warten mehr schadet als ein kaputter Bau; der Grund wird festgehalten.
