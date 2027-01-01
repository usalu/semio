# 📮️ `repo replica send` (stage `third-build-send-these-stage`, 1 January 2027)

It lies **on top of** `second-build-receiving-turn-stage` and `second-build-looks-before-sending-stage` (bases = check-15 joined with both). Nothing was built or run.

## The command

`repo replica send <path or folder>… | --all [--look | --yes] [--worktree <path>] [--language <en|de>]`

- **Look** is the default. Only `--yes`, or one single file as the path, releases. `--look` always wins.
- Paths are taken from the repository root.

## How it works

1. The command checks that the sync is on and its daemon lives. If not, it says so and writes nothing.
2. It leaves `.cache/f/send/request.json` and waits for `answer.json` (at most 10 minutes; Ctrl+C withdraws).
3. The daemon (`serve_send`) is the only writer of the list. It reads what lies beyond its marks (`read_beyond`), then looks at each listed file.
4. Released paths join the daemon's changed paths. They leave the ordinary way: windows of 256, in slices, with the look before sending.
5. A released row stays on the list with the sum `released`. Removing it would not work: a new file older than the first start is held as "old-dated".
6. Released files do not count for the new-files brake: the author has said yes.

## What stays

| found | what happens |
|---|---|
| a version by somebody else that our file is not built on (also a file on an older base) | stays listed, **named** (first 50 names) |
| deleted by another, and we had it and changed it | released: an edit beats a deletion |
| deleted by another, no row of ours | stays, named |
| looks like a private key (first 4 KiB) | stays, **counted, never named** |
| ignored | stays, counted |
| no longer there | counted |

Nothing is joined by this command. A file on an older base is named and belongs to "mine, theirs or joined".

## The exact words

| key | English | Deutsch |
|---|---|---|
| `send.outside` | That path lies outside this worktree. Nothing was changed. | Dieser Pfad liegt außerhalb dieses Arbeitsverzeichnisses. Nichts wurde geändert. |
| `send.nothing` | Name a file or a folder, or give --all. Nothing was changed. | Nenne eine Datei oder einen Ordner, oder gib --all an. Nichts wurde geändert. |
| `send.no-daemon` | The sync is not running here, so nothing was changed. Start it and run the command again. | Die Synchronisation läuft hier nicht, deshalb wurde nichts geändert. Starte sie und führe den Befehl erneut aus. |
| `send.no-answer` | The sync did not answer. The request is withdrawn; look with --look whether anything was released. | Die Synchronisation hat nicht geantwortet. Die Anfrage ist zurückgezogen; prüfe mit --look, ob etwas freigegeben wurde. |
| `send.no-list` | This machine has no readable list of unsent files. Nothing was changed. | Diese Maschine hat keine lesbare Liste ungesendeter Dateien. Nichts wurde geändert. |
| `send.unknown` | {path}: not on the list of unsent files. | {path}: steht nicht auf der Liste der ungesendeten Dateien. |
| `send.listed` | {count} file(s) on the list of unsent files were looked at. | {count} Datei(en) auf der Liste der ungesendeten Dateien wurden geprüft. |
| `send.newer` | {count} of them have a newer version by somebody else. They stay and are not sent: | {count} davon haben eine neuere Fassung von jemand anderem. Sie bleiben hier und werden nicht gesendet: |
| `send.keys` | {count} look like private keys. They stay and are never sent. | {count} sehen wie private Schlüssel aus. Sie bleiben hier und werden nie gesendet. |
| `send.ignored` | {count} are ignored files. They stay. | {count} sind ignorierte Dateien. Sie bleiben hier. |
| `send.gone` | {count} no longer exist here. | {count} gibt es hier nicht mehr. |
| `send.none` | Nothing can be sent. | Es kann nichts gesendet werden. |
| `send.look` | {count} file(s) would be sent to everybody. What is sent cannot be taken back. Run the command again with --yes to send them. | {count} Datei(en) würden an alle gesendet. Gesendetes kann nicht zurückgeholt werden. Führe den Befehl erneut mit --yes aus, um sie zu senden. |
| `send.released` | {count} file(s) are released and are being sent now. What is sent cannot be taken back. | {count} Datei(en) sind freigegeben und werden jetzt gesendet. Gesendetes kann nicht zurückgeholt werden. |

Each name under `send.newer` stands on its own line, indented by two spaces.

## Tests (engine, NOT RUN, not compiled)

- `a_look_counts_…`: a new file and a changed file on the newest base leave; an older base stays named; the key stays counted; a look changes nothing.
- `a_path_that_is_not_on_the_list_…`
- `a_released_folder_of_six_hundred_files_…`: restart between request and sending, and after the release; each file leaves once. It runs in windows of 256, not with the daemon's time slices.
- **No test** for the command itself (arguments, waiting, words) or for the daemon's one line that calls `serve_send`.

## Watch

- The TypeScript daemon does not know the sum `released`: it keeps holding such a file. Nothing is sent twice.
- If another program kept the state in between, the next start lists what is still unsent again, released or not.
- A released file can be listed again by the ordinary rules, if a newer version would replace it before it left.
- The key test is the first line only and has no exceptions list, so an allowed example key also stays.
- A file sent by somebody in the last seconds can be unseen (the trail of `v1/heads`).
- A changed file whose time is older than the version it is built on (copied with an old date) is held again by the age rule.
- If the daemon does not work (store away, retired), the command waits; it ends with "did not answer".
