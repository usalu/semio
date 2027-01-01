# The new sync program on the first Mac, by hand (g1-m14; second: g1-m10)

## What this is for
The new program keeps your unsent files when it takes over, and sends none of the old ones by itself.
It goes onto this one Mac by hand. No other Mac gets it.

**Why it matters:** on 1 January alone, four places could not be built for everybody because a NEW file had stayed behind on somebody's Mac while the files that name it had left: wgpu (00:48), nest (noon), plugin (14:04) and renderer (14:07). Today's program often never sends such a file; in the trial the new one sends it at once.

Measured on 1,427 real files of g1-m08 with an open reset (nearly the same test for both, 09:58 and 09:36):

| | today's program | new program |
|---|---|---|
| files replaced whole | 923 | 0 |
| files removed | 3 | 0 |
| old files sent by itself | 428 | 0 |
| the reset ends after | 30 s | 45 s |
| a new file while the Mac is busy | waits without a word | sends it |
| a private key | sends it | does not send it |
| your change was written on an old version and the others refused it | the newer text is laid over your file, without a word | your text stays and is on the list, the status names it |

**How long one round of the sync takes** (both real programs in a trial store with as many journal files as ours, each answer of the store 200 ms late, 1 January, 12:20 to 12:55):

| new files that wait | today's program | new program |
|---|---|---|
| none | 0.8 s | 0.8 s |
| 1 | 155 s, and it is not sent | 0.85 s, sent |
| 100 | 182 s in the middle, 344 s at the longest, none sent | 0.86 s, all sent |

On a real Mac the difference is probably smaller: it answers some questions from its own memory. Right after a start one round can take 20 s. How soon a change arrives was not measured by itself.

**What does not get better yet:** if somebody on a Mac with today's program changes the same place of a file on an old version, that Mac can keep another text than all others, as today. We watch for that on the hub. New files that lay unsent before the change stay on your Mac until we send them together with you.

## Before you begin (the script cannot see these)
- The coordinating session has said "go" for this Mac, in your chat.
- worker-readiness has made AND secured today's full list of this Mac's unsent files (name: __).
- The healers are paused for this Mac until __.
- The coordinating session says "checked": the new source is not on live.
- Nobody writes on this Mac for the next hour.
- The folder `/Users/ueli/semio-new/` holds `new-sync.zsh`, `repo`, `sum.txt` and `host.txt`.

## Four lines to type (Terminal; each line of the script says "ok" or "STOP", English and German)
**1. Check.** Changes nothing. You see: only "ok" lines, then "RESULT: all ok". Takes about half a minute (5 s in the trial, plus 15 to 25 s to sum the code of a real Mac). Any "STOP": do not go on, send the lines.
```sh
cd /Users/ueli/semio-new && zsh new-sync.zsh check
```

**2. Lay.** Checks again, asks for one typed `yes`, keeps the old program, swaps, starts. You see: "the new program runs". Takes about a minute (47 to 60 s in the trial; on a real Mac it may take longer). If something fails it puts the old program back itself and says "FAILED": stop there and tell.
```sh
zsh new-sync.zsh lay
```

**3. Look.** Changes nothing. Type it after 2 minutes, after 12 minutes and after an hour. You see: "all as it should be". If "check" said that a sealed copy is in the store, it sends (`ok`) at 2 minutes already. Otherwise it only receives at 2 minutes (`unsealed`), that is right, and sends from about 12 minutes (10 to 11 minutes in the trial). "look" also says which daemon runs: it must be "the program (native)"; if the script daemon starts, "lay" goes back by itself. Write down the number of held files and send it to worker-readiness. Takes seconds.
```sh
zsh new-sync.zsh look
```

**4. Back.** Only if needed. Asks for `yes`, switches the sync OFF, puts the old program back. The sync stays off. Takes about a minute (34 to 45 s in the trial; never tried on a real Mac).
**Warning:** what lies unsent stays on the Mac only while the sync is off. In the trial the old program, switched on again, sent 5 of 5 unsent files. So never switch it on yourself.
```sh
zsh new-sync.zsh back
```

macOS may ask for access to Documents: click Allow, and tell. If macOS blocks the file `repo`: do not override, tell.

## What you should see
If somebody else has made the same file, the program keeps YOUR file and says so in the status. There is no command to choose yet, so ask us.

## If we call you within the first hour
Switch the sync off with this one command; the program stays as it is.
```sh
printf '{"version":1,"enabled":false,"intent":"deliberate"}' > /Users/ueli/Documents/semio/.cache/f/sync.json
```
You see it is off with `zsh new-sync.zsh look`: it says "sync switch: OFF" (and then "NOT as it should be", which is expected). Leave it off until we say more. **Do not restart anything:** not the sync, not the Mac. A restart makes it worse, switching off is enough.

## Go back NOW (line 4) if
1. "look" says "NOT as it should be" twice, 5 minutes apart.
2. The coordinating session says STOP (an old file left, or files changed or vanished).
3. "look" says the installed program is no longer the new one, or the memory is over 5 GB.

## Whom to tell
The coordinating session, in your chat: after line 2, after each look, and at once on any surprise. Send `/Users/ueli/semio-new/new-sync.log`.

## Appendix: If the script stops
- Stops at "check", or before "stopping the service": nothing was changed. Send the lines.
- "the old file is back" and "the service runs again": nothing more to do. Tell.
- "the old file could NOT be put back", "the service does NOT run", or the window was closed and "look" shows no program: tell first. If nobody answers, go back by hand:

1. Sync off.
```sh
printf '{"version":1,"enabled":false,"intent":"deliberate"}' > /Users/ueli/Documents/semio/.cache/f/sync.json
```
2. Stop.
```sh
launchctl bootout gui/$(id -u)/tech.semio.fleet.replica
```
3. Wait until this shows nothing (no `kill`, no `sudo`; if it stays: do not go on).
```sh
pgrep -fl "native/repo replica run"
```
4. Go to the folder.
```sh
cd "/Users/ueli/Library/Application Support/semio/fleet/entry/native"
```
5. Put the old program back. The sum must start with `fb1d489b`.
```sh
cp repo.before repo.next && mv -f repo.next repo && cp repo.digest.before repo.digest && shasum -a 256 repo
```
6. Start ("Bootstrap failed: already loaded" is fine).
```sh
launchctl bootstrap gui/$(id -u) /Users/ueli/Library/LaunchAgents/tech.semio.fleet.replica.plist
```
7. Push.
```sh
launchctl kickstart gui/$(id -u)/tech.semio.fleet.replica
```
8. Look: "daemon is ready". The sync stays OFF until the coordinating session says "on".
```sh
repo replica status --local --worktree /Users/ueli/Documents/semio
```


---

# Das neue Sync-Programm auf dem ersten Mac, von Hand (g1-m14; zweiter: g1-m10)

## Wozu
Das neue Programm behält deine ungesendeten Dateien, wenn es übernimmt, und sendet keine alte von sich aus.
Es kommt von Hand auf diesen einen Mac. Kein anderer Mac bekommt es.

**Warum das zählt:** Allein am 1. Januar ließen sich vier Stellen für alle nicht bauen, weil eine NEUE Datei auf jemandes Mac liegen geblieben war, während die Dateien, die sie nennen, schon unterwegs waren: wgpu (00:48), nest (mittags), plugin (14:04) und renderer (14:07). Das heutige Programm sendet eine solche Datei oft nie; im Versuch sendet das neue sie sofort.

Gemessen an 1.427 echten Dateien von g1-m08 mit offenem Reset (für beide fast derselbe Versuch, 09:58 und 09:36):

| | heutiges Programm | neues Programm |
|---|---|---|
| ganz ersetzte Dateien | 923 | 0 |
| entfernte Dateien | 3 | 0 |
| von sich aus gesendete alte Dateien | 428 | 0 |
| der Reset endet nach | 30 s | 45 s |
| eine neue Datei, während der Mac beschäftigt ist | wartet ohne ein Wort | sendet sie |
| ein privater Schlüssel | sendet ihn | sendet ihn nicht |
| deine Änderung beruhte auf einer alten Fassung und die anderen haben sie abgelehnt | der neuere Text wird ohne ein Wort über deine Datei gelegt | dein Text bleibt und steht auf der Liste, der Status nennt ihn |

**Wie lange eine Runde des Syncs dauert** (beide echten Programme in einem Versuchs-Store mit so vielen Journaldateien wie unserem, jede Antwort des Stores 200 ms später, 1. Januar, 12:20 bis 12:55):

| neue Dateien, die warten | heutiges Programm | neues Programm |
|---|---|---|
| keine | 0,8 s | 0,8 s |
| 1 | 155 s, und sie wird nicht gesendet | 0,85 s, gesendet |
| 100 | 182 s in der Mitte, 344 s im längsten Fall, keine gesendet | 0,86 s, alle gesendet |

Auf einem echten Mac ist der Unterschied wohl kleiner: er beantwortet einen Teil der Fragen aus dem eigenen Speicher. Direkt nach einem Start kann eine Runde 20 s dauern. Wie schnell eine Änderung ankommt, wurde nicht eigens gemessen.

**Was noch nicht besser wird:** Ändert jemand auf einem Mac mit dem heutigen Programm dieselbe Stelle einer Datei auf einer alten Fassung, kann dieser Mac einen anderen Text behalten als alle anderen, wie heute. Wir achten auf dem Hub darauf. Neue Dateien, die vor dem Wechsel ungesendet lagen, bleiben auf deinem Mac, bis wir sie gemeinsam mit dir senden.

## Vor dem Beginn (das kann das Skript nicht sehen)
- Die koordinierende Sitzung hat für diesen Mac "los" gesagt, in deinem Chat.
- worker-readiness hat heute die volle Liste der ungesendeten Dateien dieses Macs erstellt UND gesichert (Name: __).
- Die Heiler pausieren für diesen Mac bis __.
- Die koordinierende Sitzung sagt "geprüft": der neue Quelltext ist nicht auf live.
- In der nächsten Stunde schreibt niemand auf diesem Mac.
- Der Ordner `/Users/ueli/semio-new/` enthält `new-sync.zsh`, `repo`, `sum.txt` und `host.txt`.

## Vier Zeilen zum Tippen (Terminal; jede Zeile des Skripts sagt "ok" oder "STOP", englisch und deutsch)
**1. Prüfen.** Ändert nichts. Du siehst: nur "ok"-Zeilen, dann "alles ok". Dauert etwa eine halbe Minute (im Versuch 5 s, auf einem echten Mac 15 bis 25 s mehr zum Summieren des Codes). Bei jedem "STOP": nicht weitermachen, die Zeilen schicken.
```sh
cd /Users/ueli/semio-new && zsh new-sync.zsh check
```

**2. Hinlegen.** Prüft noch einmal, fragt nach einem getippten `yes`, behält das alte Programm, tauscht, startet. Du siehst: "das neue Programm laeuft". Dauert etwa eine Minute (im Versuch 47 bis 60 s; auf einem echten Mac kann es länger dauern). Scheitert etwas, legt es selbst das alte Programm zurück und sagt "FEHLGESCHLAGEN": dann aufhören und melden.
```sh
zsh new-sync.zsh lay
```

**3. Nachsehen.** Ändert nichts. Nach 2 Minuten, nach 12 Minuten und nach einer Stunde tippen. Du siehst: "alles wie es soll". Hat "check" eine versiegelte Kopie im Store gemeldet, sendet er schon nach 2 Minuten (`ok`). Sonst empfängt er nach 2 Minuten nur (`unsealed`), das ist richtig, und sendet ab etwa 12 Minuten. "look" sagt auch, welcher Daemon läuft: es muss "the program (native) / das Programm" sein; startet der Skript-Daemon, geht "lay" selbst zurück. Die Zahl der zurückgehaltenen Dateien aufschreiben und an worker-readiness schicken. Dauert Sekunden.
```sh
zsh new-sync.zsh look
```

**4. Zurück.** Nur wenn nötig. Fragt nach `yes`, schaltet den Sync AUS, legt das alte Programm zurück. Der Sync bleibt aus. Dauert etwa eine Minute (im Versuch 34 bis 45 s; auf keinem echten Mac erprobt).
**Warnung:** was ungesendet ist, bleibt nur so lange auf dem Mac, wie der Sync aus ist. Im Versuch sendete das alte Programm, wieder eingeschaltet, 5 von 5 ungesendeten Dateien. Schalte ihn also nie selbst ein.
```sh
zsh new-sync.zsh back
```

Fragt macOS nach Zugriff auf Dokumente: Erlauben klicken, und melden. Sperrt macOS die Datei `repo`: nichts umgehen, melden.

## Was du sehen solltest
Hat jemand anderes dieselbe Datei erstellt, behält das Programm DEINE Datei und sagt es im Status. Es gibt noch keinen Befehl zum Wählen, also frag uns.

## Wenn wir dich in der ersten Stunde anrufen
Schalte den Sync mit diesem einen Befehl aus; das Programm bleibt, wie es ist.
```sh
printf '{"version":1,"enabled":false,"intent":"deliberate"}' > /Users/ueli/Documents/semio/.cache/f/sync.json
```
Dass er aus ist, siehst du mit `zsh new-sync.zsh look`: es sagt "Sync-Schalter: AUS" (und dann "NICHT wie es sein soll", das ist zu erwarten). Lass ihn aus, bis wir mehr sagen. **Starte nichts neu:** weder den Sync noch den Mac. Ein Neustart macht es schlimmer, Ausschalten genügt.

## SOFORT zurück (Zeile 4), wenn
1. "look" zweimal im Abstand von 5 Minuten "NICHT wie es sein soll" sagt.
2. die koordinierende Sitzung STOPP sagt (eine alte Datei ging raus, oder Dateien änderten sich oder verschwanden).
3. "look" sagt, das installierte Programm sei nicht mehr das neue, oder der Speicher liegt über 5 GB.

## Wem du Bescheid gibst
Der koordinierenden Sitzung, in deinem Chat: nach Zeile 2, nach jedem Nachsehen und sofort bei jeder Überraschung. Schicke `/Users/ueli/semio-new/new-sync.log`.

## Anhang: Wenn das Skript stehen bleibt
- Stopp bei "check" oder vor "halte den Dienst an": nichts wurde geändert. Zeilen schicken.
- "alte Datei ist zurueck" und "der Dienst laeuft wieder": nichts weiter tun. Melden.
- "alte Datei liess sich NICHT zuruecklegen", "der Dienst laeuft NICHT", oder das Fenster wurde geschlossen und "look" zeigt kein Programm: zuerst melden. Antwortet niemand, von Hand zurück:

1. Sync aus.
```sh
printf '{"version":1,"enabled":false,"intent":"deliberate"}' > /Users/ueli/Documents/semio/.cache/f/sync.json
```
2. Anhalten.
```sh
launchctl bootout gui/$(id -u)/tech.semio.fleet.replica
```
3. Warten, bis hier nichts erscheint (kein `kill`, kein `sudo`; bleibt es: nicht weitermachen).
```sh
pgrep -fl "native/repo replica run"
```
4. In den Ordner gehen.
```sh
cd "/Users/ueli/Library/Application Support/semio/fleet/entry/native"
```
5. Das alte Programm zurücklegen. Die Summe muss mit `fb1d489b` beginnen.
```sh
cp repo.before repo.next && mv -f repo.next repo && cp repo.digest.before repo.digest && shasum -a 256 repo
```
6. Starten ("Bootstrap failed: already loaded" ist in Ordnung).
```sh
launchctl bootstrap gui/$(id -u) /Users/ueli/Library/LaunchAgents/tech.semio.fleet.replica.plist
```
7. Anstoßen.
```sh
launchctl kickstart gui/$(id -u)/tech.semio.fleet.replica
```
8. Nachsehen: "Der Daemon ist bereit". Der Sync bleibt AUS, bis die koordinierende Sitzung "an" sagt.
```sh
repo replica status --local --worktree /Users/ueli/Documents/semio
```


---

## For us, not for the person

**Read in the source** (`second-build-check-14-folder`, boot program on live):
- Seal: a managed, healthy daemon seals `repo` locally after 60 s and publishes it under the sum in `repo.digest` after 600 s (`🏃️daemon/🛟️supervise`), then asks for the seal every 60 s (`sealRecheckMilliseconds`). Not gated by the holds, also while unsealed. A restart starts the 10 minutes anew.
- The seal takes its name from the digest the daemon started with, that is `repo.digest` (`🛡️fleet` `code()`). So the script writes the program's sum there.
- The daemon goes on to ask for a program for LIVE's code (`🔄️update`). If the store holds one under live's source digest, it is staged over ours. Read at 09:15: m14 waits for `14d52309…`, no darwin program in the store has that name. The script checks it again right before the stop. The switch of all Macs is the landing of the source.
- `boot.mjs stage-native` must NOT be used: it writes the source digest into `repo.digest`.
- The `native` hold has `released: []`, so the boot gate and `upgrade_from_store` do not fetch over ours.
- The boot program runs `native/repo` only with a self-check pass in `gate.json`, and writes that itself at the start; a failed one falls back to the script daemon.
- g1-m14 and g1-m10 each have a `supervisor-restart.json` in the store; both are carried out (same sequence in `supervisor-outcome.json`, state `restarted`).
- Neither has a `first-start.json` in the store yet.

**The script** `new-sync-by-hand.zsh` is handed over as `new-sync.zsh`, with `repo`, `sum.txt` (64 hex of the program) and `host.txt` (`g1-m14`). The manual laying steps are no longer on the page; the script is their only form.
- One difference from the order: if a step fails AFTER the new program was started, it switches the sync off before it puts the old one back, because the old program may send what the new one held. A failure before that start leaves the switch as it is.
- `look` does not see whether old files left the Mac; only the watch on the store does.
- Scratch run: `NEW_SYNC_SCRATCH=1` needs `NEW_SYNC_ENTRY`, `_WORKTREE`, `_STORE`, `_LABEL`, `_LAUNCHCTL`, `_PLIST`, `_LOG`, and refuses the real ones. Also: `NEW_SYNC_PGREP`, `_PS`, `_KNOWN` (`sum:digest`), `_STOP_WAIT`, `_START_WAIT`, `_SETTLE`. In a sandbox `ps` may be refused; set `NEW_SYNC_PS`.

**Run on scratch with both real programs** (1 January, 10:10 to 11:04, `hand-tool-trial-2027-01-01.md`): check, lay, look, back, back killed after each step, the script daemon case, the published release under the holds file, seal and publication of a hand-laid file.

**Still untried:**
1. Real `launchd`: does `bootout` end the native daemon within 60 s, also during a save; do `bootstrap` and `kickstart` bring it up.
2. A real tree and state: how long the first start and a stop take; the memory; a second start by itself to give memory back.
3. The way back of today's program over a real state of the new one (on scratch it was a tiny one).
4. macOS: whether a changed or quarantined file raises a dialog or is killed.
5. After the publication, `prune_store` on the real store (more than 4 snapshots) must keep the old program's seal, or going back only receives.
6. The script daemon was played by a stand-in that writes `state.json`.

**Uncertain:** g1-m10 published `sync: false` at 09:15; look why before it is second. g1-m10's user, paths and program were not looked at on the Mac. Healers on other Macs could load the service again during the change, hence the pause. The table's figures are as given to me.
