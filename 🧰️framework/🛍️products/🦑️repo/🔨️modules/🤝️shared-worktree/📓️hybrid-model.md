# 🤝️ Hybrid model: how changes travel between machines

English first, [Deutsch](#deutsch) below. This is the one authoritative description of how all machines and agents work together on the repository. Other documents link here and do not repeat it. The operator view (setup, commands, recovery) is the [runbook](README.md).

Each section says whether it describes **today** (read from the source on 2026-12-22) or the **goal** (wanted, not built). Never rely on a goal.

## The model

The repository is one conceptual shared worktree. Every machine has a local copy and everybody works on the same work-in-progress version. There are no branches, pull requests or merges. A change travels in one of two ways:

| | Synchronous | Asynchronous |
|---|---|---|
| What | A complete, logically coherent set: files that only work together | A small change that works on its own |
| Examples | A crate update, a new crate with its entry in `Cargo.toml`, a manifest with its lock file, a schema with all its consumers, a rename with all its importers | A function body, a test, a text, a document |
| Aim | Everybody gets all of it at once, as fast as possible | Changes are batched, so that running builds of others don't break |
| What you do | Stage it, check it, land it with `repo land`; or edit in place as a [change set](📓️change-sets.md) | Save finished edits, in groups that belong together |

The test: **would anybody's build fail if they had only some of your files?** Then it is a synchronous set, however small it is. If not, it is asynchronous.

## Today

### One transport for everything

There is no switch between the two ways. The replica daemon treats every saved file the same: it publishes the file to the journal of this machine in the store, and every other machine applies it. The two ways differ only in how you prepare the change.

- **Speed.** A save usually reaches the store within about a second. When another machine applies it depends on that machine's backlog: from about a second up to more than 30 minutes (seen on g1-m15 on 2026-12-22). Never assume that others already have your change, or that you have theirs. `repo replica status` shows how many files wait on this machine.
- **Order.** Sources and manifests (`Cargo.toml`, `package.json`, lock files, `.rs`, `.ts`, `.json`, …) are applied before other files, newest first. Nothing checks that a file named by a manifest or an import is already there.
- **Same file, two writers.** Normally the later write wins on every machine. When the changes touch different lines and the common base is available, they are merged. Nothing blocks.

### Sets are guessed, not declared

The daemon marks files as one set by itself. You cannot declare a set or mark it as complete.

- **Forming a set.** All files that one publish pass finds become one set, `{id, size}` in each journal event. The pass starts about 150 ms after the first change it notices, later on a busy machine. So a slow save sequence is split into several sets, and unrelated edits can share one.
- **Limits.** 2 to 256 files and at most 64 MiB; more bytes are split into several sets. **A pass with more than 256 files is not marked at all**, and its files are applied one by one. Paths below `.git/` and single files above 64 MiB are never members.
- **Applying a set.** The receiver waits for all members and then swaps them in together, or none.
- **When the protection ends.** The files are applied one by one when members are still missing 5 minutes after the receiver first saw the set, or when the set is **older than 15 minutes**. A machine with a backlog of more than 15 minutes therefore gets no complete sets.
- **Conflicts.** A member that conflicts with a local edit leaves the set; the others are applied without it.
- One waiting set does not hold up the others.

### `repo land`: the way for a complete set

`repo land` checks a staged set against a copy of the live tree with your files on top: outdated bases, imports without a target, types, Rust, declared tests. Then it renames all files into place in one go, new files first, each import before its importer, deletions last. Because the files appear together, the daemon normally publishes them as one set. This is likely but not guaranteed: `repo land` does not tell the daemon that the files belong together.

- A landing holds at most 512 files and 32 MiB. Above 256 files it travels unmarked.
- `Cargo.toml`, `package.json` and `📋️project.json` land only in the first 5 minutes of every quarter hour. Files of the build, caching and process modules wait up to 15 minutes for a graph read that uses them. Everything else, including `Cargo.lock` on its own, lands at once.
- `repo land batch <dir>…` lands several stages as one batch.
- A landing does **not** wait for running Cargo builds, here or on other machines.

### What protects a running build

- `repo cargo`, `repo test-file`, `repo typecheck` and `repo land` wait up to 2 minutes while a machine reports a half-finished edit. Only the TypeScript daemon writes these reports. The native daemon doesn't, so on machines that run it this protection is missing.
- A run finishes with the build tool it started with, or restarts itself.
- **Sources are not protected.** The daemon applies incoming files while a build runs. Ordinary saves are not batched, and an edit in a widely used crate makes everybody rebuild its dependents.

### `.git` today

Part of `.git` is shared: `HEAD`, `packed-refs`, `objects` and `refs` (except `refs/codex` and `refs/copilot`). The index, configuration, logs and hooks stay local; the archivist's stage reaches the others through its own records. A commit, a moved branch or a deleted ref on any machine therefore reaches **all** machines. That is why only the archivist runs git commands that change something. Details: [Git state](README.md#git-state).

## Goal

None of this exists yet.

1. **Declared sets.** The author opens a set, adds files and closes it. It has no 256-file limit and does not depend on when files were saved.
2. **Whole or not at all.** An incomplete set stays visible as waiting and is never applied in parts because of its age.
3. **Synchronous means fast.** Complete sets go ahead of single files and of any backlog, and need no quarter-hour slot.
4. **Asynchronous means batched.** Small changes are collected and applied when they don't disturb a running build, for example between two builds.
5. **Builds see one state.** A build reads the sources as they were when it started.
6. **Interface changes are checked first.** A changed interface of a widely used crate leaves the machine only after its dependents compile. The decision rule exists (`rustDecideV1` in `🦀️rust-change/🛡️guard`), but the daemon doesn't use it.

## What you do

### Which way?

| Change | Way |
|---|---|
| New file **and** the line that names it (module list, manifest, import) | Synchronous |
| `Cargo.toml` or `package.json`, always with the lock file | Synchronous |
| Schema, protocol or public interface with all its consumers | Synchronous |
| Rename, move or deletion with all references | Synchronous |
| Source of generated files, with the regenerated files | Synchronous |
| Body of a function, a test, a text, a document | Asynchronous |
| Many small edits in a widely used crate | Asynchronous: stage them and land them once |

### Land a synchronous set

```bash
repo claim add <path>... --note="<what you change>"
```
```bash
repo land checkout <stage> <path>...
```

Edit the copies in `<stage>/tree/`, create new files there, and stage removals with `repo land delete <stage> <path>...`. Put the stage into your ticket folder below `🗑️generated`. Then:

```bash
repo stage lock <stage>
```
```bash
repo land check <stage>
```
```bash
repo land <stage> --title="<what it is>"
```
```bash
repo claim release --fixed <path>...
```

`repo stage lock` is only needed when a `Cargo.toml` changed. **A set is complete when `repo land check` passes**; there is no other marker today. Keep it at 256 files or fewer. A larger change is split into sets that each work on their own: first add the new, then switch the consumers, then remove the old.

### Before you touch manifests, lock files, schemas or generated files

1. `repo claim who <path>...` shows who is editing them. A claim is a notice, not a lock.
2. `repo replica status` shows the backlog. With many files waiting, your copy is outdated: let it shrink first.
3. Use a stage. A half-edited manifest in the live tree reaches everybody.
4. Install with frozen or locked flags unless you mean to change dependencies.
5. Regenerate lock files and generated files with their tool, never by hand, and in the same set as their source.
6. A new generated or machine-local path goes into the root `.gitignore` **before** it is created.

### Don't break running builds

- Save only finished edits: when you create a file and its import, save the file first.
- `repo fleet status` shows what is running. Hold back edits in widely used crates and root manifests while long builds depend on them, and land them once.
- For your own long build, note that sources can change under it. If it fails in a file you didn't touch, check that file again before you look for the cause in your own code.

### An import or manifest arrived before its file

1. Run `repo replica status`. If files are waiting, the missing one is probably among them: wait and work on something that doesn't depend on it.
2. **Don't create a placeholder and don't remove the import or manifest line.** Your version would be the newest and would overwrite the real one everywhere.
3. If the queue is empty and the file is still missing, its author has not saved or shared it. Ask them (`repo claim who <path>`, the ticket) and report it with `repo blocker report --category=replica`. If `repo` itself refuses to run, use the fallback entry described in the [blockers README](../🚧️blockers/README.md).

### Conflicts and held changes

- `repo replica conflicts` lists edits that lost to a newer write. The lost bytes are in `.cache/f/lost/` and can be written out with `repo replica conflicts --show <sha256> --out <file>`. Merge them by hand into the current file, save, then run `repo replica conflicts --ack`.
- A change is **held** when it was made on an outdated version, brings back old content in several files at once, or deletes very much. The file keeps the version of the others and your bytes are kept. Redo the edit on the current file.
- `repo replica confirm`, `undo`, `restore`, `quarantine` and `intend` decide for the whole fleet. Leave them to the operator, even when `status` suggests `confirm`.

### The store is slow or offline

- Keep working. Local edits and builds continue, and changes are published when the store returns.
- Don't change manifests, lock files or shared interfaces, and don't land sets. You are working on an old version, and such changes would be held or collide.
- With a backlog of more than about 15 minutes, treat arriving sets as incomplete.
- Don't restart the daemon and don't switch synchronisation off. Report it with `repo blocker report --category=replica`.
- Long offline work is not supported.

### Never

- Run git commands that change the repository or the working tree. The only exception is the archivist, through the `commit` and `micro-commit` skills.
- Create a second worktree or branch.
- Regenerate a lock file in the live tree as a side effect of a build.
- Overwrite a file with an older version (from a backup, an archive or an old copy).
- Stop because somebody else works in the same area. Claim, re-read the file before each edit, and go on.

## Gaps between goal and code

| Goal | Today | Where |
|---|---|---|
| Declared sets | Guessed from one publish pass | `mark_sets` in `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs` |
| Any size | Over 256 files: unmarked; a landing may hold 512 | `SetPolicy` in `🎣️tiers/🧬️schema/🔣️.json`, `limits` in `🚉️land/🔣️.json` |
| Whole or not at all | Given up after 5 minutes, ignored after 15 | `set_verdict` in `🎣️tiers/🦀️.rs` |
| You are told when a set was given up | The texts exist, but no code prints them | `sets.*` in `🔁️replica/📖️texts/🔣️.json` |
| A landing is one set | Not passed on to the daemon | `landApplyV1` in `🚉️land/🟦️.ts` |
| Sets ahead of a backlog | Applying and publishing share one thread; below 2,000 waiting files applying gets 500 ms per turn, and a turn took 2 to 3 minutes on 2026-12-22 | `follow_slice_milliseconds` in `🔁️replica/🏃️daemon/🦀️.rs` |
| Synchronous is fast | Manifests wait for the quarter-hour slot | `cadence` in `🚉️land/🔣️.json` |
| Small changes are batched | Every save goes out with the next pass | the same daemon |
| Builds see one state | Incoming files are applied during builds | no code found |
| Half-finished edits are reported | Only by the TypeScript daemon | `🔁️replica/🚒️edit-health` |
| Interface changes are checked first | Rule exists, not connected | `🦀️rust-change/🛡️guard/🟦️.ts` |

`🔁️replica` and `🎣️tiers` are in this module, `🚉️land` and `🦀️rust-change` in [`📚️library/🏗️build`](../📚️library/🏗️build).

# Deutsch

Das ist die einzige maßgebliche Beschreibung, wie alle Maschinen und Agenten gemeinsam am Repository arbeiten. Andere Dokumente verlinken hierher und wiederholen nichts. Die Sicht des Betreibers (Einrichtung, Befehle, Wiederherstellung) ist das [Runbook](README.md).

Jeder Abschnitt sagt, ob er **heute** beschreibt (am 2026-12-22 im Quellcode nachgelesen) oder das **Ziel** (gewollt, nicht gebaut). Verlass dich nie auf ein Ziel.

## Das Modell

Das Repository ist ein gedanklich gemeinsamer Arbeitsbaum. Jede Maschine hat eine lokale Kopie, und alle arbeiten an derselben Fassung. Es gibt keine Branches, Pull Requests oder Merges. Eine Änderung reist auf einem von zwei Wegen:

| | Synchron | Asynchron |
|---|---|---|
| Was | Ein vollständiges, logisch zusammenhängendes Paket: Dateien, die nur gemeinsam funktionieren | Eine kleine Änderung, die für sich allein funktioniert |
| Beispiele | Ein Crate-Update, ein neues Crate mit seinem Eintrag in `Cargo.toml`, ein Manifest mit Lockdatei, ein Schema mit allen Verbrauchern, eine Umbenennung mit allen Importen | Ein Funktionsrumpf, ein Test, ein Text, ein Dokument |
| Zweck | Alle bekommen alles auf einmal, so schnell wie möglich | Änderungen werden gebündelt, damit laufende Builds anderer nicht brechen |
| Was du tust | Vorbereiten (Stage), prüfen und mit `repo land` landen; oder direkt bearbeiten als [Änderungssatz](📓️change-sets.md) | Fertige Änderungen speichern, Zusammengehöriges gemeinsam |

Die Probe: **Würde ein Build scheitern, wenn jemand nur einen Teil deiner Dateien hätte?** Dann ist es ein synchrones Paket, auch wenn es klein ist. Sonst ist es asynchron.

## Heute

### Ein Transport für alles

Es gibt keinen Schalter zwischen den beiden Wegen. Der Replikat-Daemon behandelt jede gespeicherte Datei gleich: Er veröffentlicht sie im Journal dieser Maschine im Store, und jede andere Maschine wendet sie an. Die beiden Wege unterscheiden sich nur darin, wie du die Änderung vorbereitest.

- **Tempo.** Eine gespeicherte Datei ist meist nach etwa einer Sekunde im Store. Wann eine andere Maschine sie anwendet, hängt von deren Rückstand ab: von etwa einer Sekunde bis über 30 Minuten (gesehen auf g1-m15 am 2026-12-22). Nimm nie an, dass andere deine Änderung schon haben oder du ihre. `repo replica status` zeigt, wie viele Dateien auf dieser Maschine warten.
- **Reihenfolge.** Quellen und Manifeste (`Cargo.toml`, `package.json`, Lockdateien, `.rs`, `.ts`, `.json`, …) kommen vor anderen Dateien, die neuesten zuerst. Niemand prüft, ob eine Datei, die ein Manifest oder Import nennt, schon da ist.
- **Zwei schreiben dieselbe Datei.** Normalerweise gewinnt auf jeder Maschine die spätere Fassung. Betreffen die Änderungen verschiedene Zeilen und ist die gemeinsame Basis vorhanden, werden sie zusammengeführt. Nichts blockiert.

### Pakete werden erraten, nicht deklariert

Der Daemon fasst Dateien von selbst zu einem Paket zusammen. Du kannst ein Paket weder deklarieren noch als vollständig markieren.

- **Entstehung.** Alle Dateien, die ein Veröffentlichungslauf findet, werden ein Paket, im Journal `{id, size}` an jedem Ereignis. Der Lauf startet etwa 150 ms nach der ersten bemerkten Änderung, auf einer ausgelasteten Maschine später. Wer langsam nacheinander speichert, erzeugt also mehrere Pakete, und Änderungen ohne Bezug zueinander können in einem landen.
- **Grenzen.** 2 bis 256 Dateien und höchstens 64 MiB; mehr Bytes werden auf mehrere Pakete verteilt. **Ein Lauf mit mehr als 256 Dateien wird gar nicht markiert**, seine Dateien werden einzeln angewendet. Pfade unter `.git/` und einzelne Dateien über 64 MiB gehören nie dazu.
- **Anwenden.** Der Empfänger wartet auf alle Mitglieder und tauscht sie dann gemeinsam ein, oder keines.
- **Wann der Schutz endet.** Die Dateien werden einzeln angewendet, wenn 5 Minuten, nachdem der Empfänger das Paket zuerst sah, noch Mitglieder fehlen, oder wenn das Paket **älter als 15 Minuten** ist. Eine Maschine mit mehr als 15 Minuten Rückstand bekommt also keine vollständigen Pakete.
- **Konflikte.** Ein Mitglied, das mit einer lokalen Änderung kollidiert, verlässt das Paket; die übrigen werden ohne es angewendet.
- Ein wartendes Paket hält die anderen nicht auf.

### `repo land`: der Weg für ein vollständiges Paket

`repo land` prüft einen vorbereiteten Änderungssatz an einer Kopie des Live-Baums mit deinen Dateien darüber: veraltete Basen, Importe ohne Ziel, Typen, Rust, deklarierte Tests. Danach benennt es alle Dateien in einem Zug an ihren Platz um: neue zuerst, jeder Import vor seinem Importeur, Löschungen zuletzt. Weil die Dateien zusammen erscheinen, veröffentlicht der Daemon sie in der Regel als ein Paket. Das ist wahrscheinlich, aber nicht garantiert: `repo land` teilt dem Daemon nicht mit, dass die Dateien zusammengehören.

- Eine Landung fasst höchstens 512 Dateien und 32 MiB. Über 256 Dateien reist sie unmarkiert.
- `Cargo.toml`, `package.json` und `📋️project.json` landen nur in den ersten 5 Minuten jeder Viertelstunde. Dateien der Build-, Caching- und Prozess-Module warten bis zu 15 Minuten auf einen Graph-Lauf, der sie liest. Alles andere, auch `Cargo.lock` allein, landet sofort.
- `repo land batch <Ordner>…` landet mehrere Stages als ein Bündel.
- Eine Landung wartet **nicht** auf laufende Cargo-Builds, weder hier noch auf anderen Maschinen.

### Was einen laufenden Build schützt

- `repo cargo`, `repo test-file`, `repo typecheck` und `repo land` warten bis zu 2 Minuten, solange eine Maschine eine halb fertige Änderung meldet. Diese Meldungen schreibt nur der TypeScript-Daemon. Der native Daemon tut es nicht; auf Maschinen mit ihm fehlt dieser Schutz.
- Ein Lauf endet mit dem Build-Werkzeug, mit dem er begann, oder startet sich selbst neu.
- **Quellen sind nicht geschützt.** Der Daemon wendet eingehende Dateien auch während eines Builds an. Gewöhnliche Speicherungen werden nicht gebündelt, und eine Änderung an einem viel genutzten Crate lässt bei allen die abhängigen Crates neu bauen.

### `.git` heute

Ein Teil von `.git` ist geteilt: `HEAD`, `packed-refs`, `objects` und `refs` (außer `refs/codex` und `refs/copilot`). Index, Konfiguration, Logs und Hooks bleiben lokal; der Stage des Archivars erreicht die anderen über eigene Einträge. Ein Commit, ein verschobener Branch oder ein gelöschter Ref erreicht deshalb **alle** Maschinen. Darum führt nur der Archivar verändernde Git-Befehle aus. Einzelheiten: [Git state](README.md#git-state).

## Ziel

Nichts davon gibt es bisher.

1. **Deklarierte Pakete.** Der Autor öffnet ein Paket, fügt Dateien hinzu und schließt es. Es hat keine Grenze von 256 Dateien und hängt nicht davon ab, wann gespeichert wurde.
2. **Ganz oder gar nicht.** Ein unvollständiges Paket bleibt sichtbar wartend und wird nie wegen seines Alters in Teilen angewendet.
3. **Synchron heißt schnell.** Vollständige Pakete kommen vor einzelnen Dateien und vor jedem Rückstand und brauchen kein Viertelstundenfenster.
4. **Asynchron heißt gebündelt.** Kleine Änderungen werden gesammelt und angewendet, wenn sie keinen laufenden Build stören, zum Beispiel zwischen zwei Builds.
5. **Builds sehen einen Stand.** Ein Build liest die Quellen so, wie sie bei seinem Start waren.
6. **Schnittstellen werden zuerst geprüft.** Eine geänderte Schnittstelle eines viel genutzten Crates verlässt die Maschine erst, wenn die abhängigen Crates kompilieren. Die Entscheidungsregel gibt es (`rustDecideV1` in `🦀️rust-change/🛡️guard`), der Daemon nutzt sie aber nicht.

## Was du tust

### Welcher Weg?

| Änderung | Weg |
|---|---|
| Neue Datei **und** die Zeile, die sie nennt (Modulliste, Manifest, Import) | Synchron |
| `Cargo.toml` oder `package.json`, immer mit der Lockdatei | Synchron |
| Schema, Protokoll oder öffentliche Schnittstelle mit allen Verbrauchern | Synchron |
| Umbenennen, Verschieben oder Löschen mit allen Verweisen | Synchron |
| Quelle generierter Dateien, mit den neu erzeugten Dateien | Synchron |
| Rumpf einer Funktion, ein Test, ein Text, ein Dokument | Asynchron |
| Viele kleine Änderungen an einem viel genutzten Crate | Asynchron: vorbereiten und einmal landen |

### Ein synchrones Paket landen

```bash
repo claim add <Pfad>... --note="<was du änderst>"
```
```bash
repo land checkout <Stage> <Pfad>...
```

Bearbeite die Kopien in `<Stage>/tree/`, lege neue Dateien dort an und bereite Löschungen mit `repo land delete <Stage> <Pfad>...` vor. Lege den Stage in deinem Ticketordner unter `🗑️generated` ab. Danach:

```bash
repo stage lock <Stage>
```
```bash
repo land check <Stage>
```
```bash
repo land <Stage> --title="<was es ist>"
```
```bash
repo claim release --fixed <Pfad>...
```

`repo stage lock` ist nur nötig, wenn sich eine `Cargo.toml` geändert hat. **Ein Paket ist vollständig, wenn `repo land check` besteht**; eine andere Markierung gibt es heute nicht. Bleib bei höchstens 256 Dateien. Eine größere Änderung wird in Pakete geteilt, die je für sich funktionieren: erst das Neue hinzufügen, dann die Verbraucher umstellen, dann das Alte entfernen.

### Bevor du Manifeste, Lockdateien, Schemas oder generierte Dateien anfasst

1. `repo claim who <Pfad>...` zeigt, wer sie bearbeitet. Ein Anspruch ist ein Hinweis, keine Sperre.
2. `repo replica status` zeigt den Rückstand. Warten viele Dateien, ist deine Kopie veraltet: Lass ihn erst kleiner werden.
3. Nutze einen Stage. Ein halb bearbeitetes Manifest im Live-Baum erreicht alle.
4. Installiere mit eingefrorenen oder gesperrten Versionen, außer du willst Abhängigkeiten ändern.
5. Erzeuge Lockdateien und generierte Dateien mit ihrem Werkzeug, nie von Hand, und im selben Paket wie ihre Quelle.
6. Ein neuer generierter oder maschinenlokaler Pfad kommt in die `.gitignore` der Wurzel, **bevor** er entsteht.

### Laufende Builds nicht brechen

- Speichere nur fertige Änderungen: Legst du eine Datei und ihren Import an, speichere zuerst die Datei.
- `repo fleet status` zeigt, was läuft. Halte Änderungen an viel genutzten Crates und an den Manifesten der Wurzel zurück, solange lange Builds davon abhängen, und lande sie einmal.
- Bei deinem eigenen langen Build können sich die Quellen ändern. Scheitert er in einer Datei, die du nicht angefasst hast, prüfe sie erneut, bevor du die Ursache bei dir suchst.

### Ein Import oder Manifest kam vor seiner Datei an

1. Führe `repo replica status` aus. Warten Dateien, ist die fehlende wahrscheinlich darunter: Warte und arbeite an etwas, das nicht davon abhängt.
2. **Lege keinen Platzhalter an und entferne die Zeile im Import oder Manifest nicht.** Deine Fassung wäre die neueste und würde die echte überall überschreiben.
3. Ist die Warteschlange leer und fehlt die Datei weiter, hat ihr Autor sie nicht gespeichert oder nicht geteilt. Frag nach (`repo claim who <Pfad>`, das Ticket) und melde es mit `repo blocker report --category=replica`. Verweigert `repo` selbst den Start, nutze den Ersatzeinstieg aus dem [Blocker-README](../🚧️blockers/README.md).

### Konflikte und zurückgehaltene Änderungen

- `repo replica conflicts` listet Änderungen, die gegen eine neuere Fassung verloren haben. Die verlorenen Bytes liegen unter `.cache/f/lost/` und lassen sich mit `repo replica conflicts --show <sha256> --out <Datei>` ausgeben. Führe sie von Hand in die aktuelle Datei ein, speichere und bestätige mit `repo replica conflicts --ack`.
- Eine Änderung wird **zurückgehalten**, wenn sie auf einer veralteten Fassung entstand, in mehreren Dateien zugleich alten Inhalt zurückbringt oder sehr viel löscht. Die Datei behält die Fassung der anderen, deine Bytes bleiben aufbewahrt. Mach die Änderung auf der aktuellen Datei noch einmal.
- `repo replica confirm`, `undo`, `restore`, `quarantine` und `intend` entscheiden für die ganze Flotte. Überlass sie dem Betreiber, auch wenn `status` zu `confirm` rät.

### Der Store ist langsam oder nicht erreichbar

- Arbeite weiter. Lokale Änderungen und Builds laufen, und Änderungen gehen hinaus, sobald der Store zurück ist.
- Ändere keine Manifeste, Lockdateien oder geteilten Schnittstellen und lande keine Pakete. Du arbeitest auf einem alten Stand, und solche Änderungen würden zurückgehalten oder kollidieren.
- Behandle ankommende Pakete ab etwa 15 Minuten Rückstand als unvollständig.
- Starte den Daemon nicht neu und schalte die Synchronisierung nicht ab. Melde es mit `repo blocker report --category=replica`.
- Langes Arbeiten ohne Verbindung wird nicht unterstützt.

### Niemals

- Git-Befehle ausführen, die das Repository oder den Arbeitsbaum verändern. Einzige Ausnahme ist der Archivar, über die Skills `commit` und `micro-commit`.
- Einen zweiten Worktree oder Branch anlegen.
- Eine Lockdatei im Live-Baum als Nebenwirkung eines Builds neu erzeugen.
- Eine Datei mit einer älteren Fassung überschreiben (aus einer Sicherung, einem Archiv oder einer alten Kopie).
- Aufhören, weil jemand anderes am selben Bereich arbeitet. Beanspruche die Dateien, lies sie vor jeder Änderung neu und mach weiter.

## Lücken zwischen Ziel und Code

| Ziel | Heute | Wo |
|---|---|---|
| Deklarierte Pakete | Aus einem Veröffentlichungslauf erraten | `mark_sets` in `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs` |
| Jede Größe | Über 256 Dateien unmarkiert; eine Landung darf 512 haben | `SetPolicy` in `🎣️tiers/🧬️schema/🔣️.json`, `limits` in `🚉️land/🔣️.json` |
| Ganz oder gar nicht | Nach 5 Minuten aufgegeben, nach 15 ignoriert | `set_verdict` in `🎣️tiers/🦀️.rs` |
| Du erfährst, wenn ein Paket aufgegeben wurde | Die Texte gibt es, aber kein Code gibt sie aus | `sets.*` in `🔁️replica/📖️texts/🔣️.json` |
| Eine Landung ist ein Paket | Wird dem Daemon nicht mitgeteilt | `landApplyV1` in `🚉️land/🟦️.ts` |
| Pakete vor dem Rückstand | Anwenden und Veröffentlichen teilen sich einen Thread; unter 2.000 wartenden Dateien bekommt das Anwenden 500 ms je Durchgang, und ein Durchgang dauerte am 2026-12-22 2 bis 3 Minuten | `follow_slice_milliseconds` in `🔁️replica/🏃️daemon/🦀️.rs` |
| Synchron ist schnell | Manifeste warten auf das Viertelstundenfenster | `cadence` in `🚉️land/🔣️.json` |
| Kleine Änderungen werden gebündelt | Jede Speicherung geht mit dem nächsten Lauf hinaus | derselbe Daemon |
| Builds sehen einen Stand | Eingehende Dateien werden während Builds angewendet | kein Code gefunden |
| Halb fertige Änderungen werden gemeldet | Nur vom TypeScript-Daemon | `🔁️replica/🚒️edit-health` |
| Schnittstellen werden zuerst geprüft | Regel vorhanden, nicht angeschlossen | `🦀️rust-change/🛡️guard/🟦️.ts` |

`🔁️replica` und `🎣️tiers` liegen in diesem Modul, `🚉️land` und `🦀️rust-change` in [`📚️library/🏗️build`](../📚️library/🏗️build).
