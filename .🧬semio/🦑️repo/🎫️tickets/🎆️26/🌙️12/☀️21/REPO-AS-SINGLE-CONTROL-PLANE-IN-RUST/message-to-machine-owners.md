# ✉️ Message to the owners of the other machines

Ready to send, with the two files of the folder `look-back` attached (`look-back.py`, `look-back.ps1`). When the new version has arrived on a machine, the owner needs a second, short message; its text stands below.

## Now

**English**

> Please leave the sync of the semio folder switched off on your machine for now. We found faults in it and are repairing them. One of them concerns your own git folder, even while the sync is off: a background program can delete git's lock file `.git/index.lock` once it is older than two minutes and no program named "git" is running. If you use an editor or another tool that works with git on its own, let it finish before you start a second one on the same folder. If git suddenly misses its remotes or your own settings, or files show up that you had hidden, do not repair anything by hand. Look for a copy under `.cache/f/lost` first and write to me. You do not need to install or restart anything today. I will write to you when the new version is there.
>
> One quick check, please. Open a terminal in the semio folder and run this line. It only lists folder names and changes nothing.
>
> macOS / Linux:
>
> ```bash
> find .cache/f/lost -maxdepth 1 -type d -name '*-git-config' 2>/dev/null
> ```
>
> Windows (PowerShell):
>
> ```powershell
> Get-ChildItem .cache\f\lost -Directory -Filter *-git-config -Name -ErrorAction SilentlyContinue
> ```
>
> No output: there is nothing to do. If a folder is listed, it holds an old copy of your git settings, and other machines of our group could have fetched it. Look into the file `config` in that folder. If a password or token stands in it, for example inside an address, renew it at that service. Then write to me that you found one, but do not send me the content.
>
> One more thing to know. If you keep passwords or keys in files of the semio folder, for example in a file named `.env` or in a folder named `secrets`, the other machines of our group could read these files so far. I know of no case where that happened. It is being repaired. If not everyone in the group may see them, please renew them, but only after I have written that the new version is installed on your machine. Until then, new ones could be read as well.
>
> If you want to look back: your machine keeps the last 2,000 or so answers it gave to other machines. The attached script goes through them. It prints date, asking machine and file name, never the content, and it changes nothing. macOS and Linux: `python3 look-back.py`. Windows: `powershell -ExecutionPolicy Bypass -File look-back.ps1`. The last line says how many private files were found and how far back the answers reach. That is often only a few hours. "0 found" therefore means only that none of these last answers contains one, not that it never happened. If something is found, renew it as described above and tell me the number.

**Deutsch**

> Bitte lass den Abgleich des semio-Ordners auf deinem Rechner vorerst ausgeschaltet. Wir haben darin Fehler gefunden und beheben sie gerade. Einer betrifft deinen eigenen Git-Ordner, auch bei ausgeschaltetem Abgleich: Ein Hintergrundprogramm kann die Sperrdatei `.git/index.lock` löschen, wenn sie älter als zwei Minuten ist und kein Programm namens „git“ läuft. Wenn du einen Editor oder ein anderes Werkzeug nutzt, das selbst mit Git arbeitet, lass es fertig werden, bevor du ein zweites im selben Ordner startest. Falls Git plötzlich seine Gegenstellen oder deine eigenen Einstellungen nicht mehr kennt oder Dateien auftauchen, die du ausgeblendet hattest, repariere nichts von Hand. Sieh zuerst nach einer Kopie unter `.cache/f/lost` und schreib mir. Du musst heute nichts installieren oder neu starten. Ich melde mich, wenn die neue Version da ist.
>
> Bitte noch eine kurze Prüfung. Öffne ein Terminal im semio-Ordner und führe diese Zeile aus. Sie zeigt nur Ordnernamen und ändert nichts.
>
> macOS / Linux:
>
> ```bash
> find .cache/f/lost -maxdepth 1 -type d -name '*-git-config' 2>/dev/null
> ```
>
> Windows (PowerShell):
>
> ```powershell
> Get-ChildItem .cache\f\lost -Directory -Filter *-git-config -Name -ErrorAction SilentlyContinue
> ```
>
> Keine Ausgabe: Es ist nichts zu tun. Wird ein Ordner angezeigt, enthält er eine alte Kopie deiner Git-Einstellungen, und andere Rechner unserer Gruppe hätten sie abrufen können. Sieh in die Datei `config` in diesem Ordner. Steht dort ein Passwort oder Token, zum Beispiel in einer Adresse, erneuere es beim jeweiligen Dienst. Schreib mir dann, dass du eine gefunden hast, aber schick mir nicht den Inhalt.
>
> Noch etwas zur Kenntnis: Falls du Passwörter oder Schlüssel in Dateien des semio-Ordners aufbewahrst, zum Beispiel in einer Datei namens `.env` oder in einem Ordner namens `secrets`, konnten die anderen Rechner unserer Gruppe diese Dateien bisher lesen. Mir ist kein Fall bekannt, in dem das geschehen ist. Es wird gerade behoben. Falls nicht alle in der Gruppe sie sehen dürfen, erneuere sie bitte, aber erst, wenn ich geschrieben habe, dass die neue Version auf deinem Rechner installiert ist. Bis dahin könnten auch neue gelesen werden.
>
> Falls du zurückschauen möchtest: Dein Rechner bewahrt ungefähr die letzten 2.000 Antworten auf, die er anderen Rechnern gegeben hat. Das angehängte Skript geht sie durch. Es zeigt Datum, fragenden Rechner und Dateiname, nie den Inhalt, und ändert nichts. macOS und Linux: `python3 look-back.py`. Windows: `powershell -ExecutionPolicy Bypass -File look-back.ps1`. Die letzte Zeile sagt, wie viele private Dateien gefunden wurden und wie weit die Antworten zurückreichen. Das sind oft nur wenige Stunden. „0 gefunden“ heißt deshalb nur, dass keine dieser letzten Antworten eine enthält, nicht, dass es nie geschehen ist. Wird etwas gefunden, erneuere es wie oben beschrieben und nenne mir die Anzahl.

## Later, when the new version is on the machine

It applies per machine: send it to an owner only when that machine can have the new version. What counts is the INSTALLED gate, not the source: from gate 46 on (`mesh-lost-shared`, in the live source since 23 December, 21:10) private files are no longer handed out. Before that, renewed passwords could be read as well.

How to see the version of a machine:

- **On the machine itself**, with the line in the message. It reads the installed file, which answers every call.
- **From here for all machines** only once `mesh-read-digest` (gate 50) is installed here and there: `mesh.mjs status` then names the machines with an older gate and those not heard from. Until then the mesh status does not show the gate version, so the owner's answer is the only proof.
- This Mac: gate 44 on 23 December, 21:11, so NOT protected yet at that time.

**English**

> The new version is there. Please restart your computer once, so that the old background program ends. Leave the sync switched off until I write that all machines are ready.
>
> Then run this line. It only reads a version number.
>
> macOS / Linux:
>
> ```bash
> grep -o 'meshGateVersionV1=[0-9]*' "$HOME/Library/Application Support/semio/fleet/mesh/mesh.mjs" "$HOME/.local/share/semio/fleet/mesh/mesh.mjs" 2>/dev/null
> ```
>
> Windows (PowerShell):
>
> ```powershell
> Select-String -Path "$env:LOCALAPPDATA\semio\fleet\mesh\mesh.mjs" -Pattern 'meshGateVersionV1=\d+' | ForEach-Object { $_.Matches.Value }
> ```
>
> If the number is 46 or higher, your machine no longer hands out private files. If you keep passwords or keys in files of the semio folder that not everyone in our group may see, please renew them now. If the number is lower, or nothing appears, wait with renewing and send me the output.

**Deutsch**

> Die neue Version ist da. Bitte starte deinen Rechner einmal neu, damit das alte Hintergrundprogramm endet. Lass den Abgleich ausgeschaltet, bis ich schreibe, dass alle Rechner so weit sind.
>
> Führe danach diese Zeile aus. Sie liest nur eine Versionsnummer.
>
> macOS / Linux:
>
> ```bash
> grep -o 'meshGateVersionV1=[0-9]*' "$HOME/Library/Application Support/semio/fleet/mesh/mesh.mjs" "$HOME/.local/share/semio/fleet/mesh/mesh.mjs" 2>/dev/null
> ```
>
> Windows (PowerShell):
>
> ```powershell
> Select-String -Path "$env:LOCALAPPDATA\semio\fleet\mesh\mesh.mjs" -Pattern 'meshGateVersionV1=\d+' | ForEach-Object { $_.Matches.Value }
> ```
>
> Ist die Zahl 46 oder höher, gibt dein Rechner keine privaten Dateien mehr heraus. Falls du Passwörter oder Schlüssel in Dateien des semio-Ordners aufbewahrst, die nicht alle in unserer Gruppe sehen dürfen, erneuere sie bitte jetzt. Ist die Zahl kleiner oder erscheint nichts, warte mit dem Erneuern und schick mir die Ausgabe.

## Not checked

- Which version and which background program run on which machine. The faults were found by reading the current source, not on the machines.
- Whether a restart of the computer is enough everywhere, for example in containers. There the container has to be started again.
- The line for macOS and Linux was tried here, with and without such a folder. The line for Windows was not tried.
- This Mac has no such folder. No case is known in which a copy was fetched.
- The sentence about passwords and keys rests on reading the source. Whether such files exist on a machine, and whether one was ever read, was not checked.
- `look-back.py` was tried here on invented answers (found all five made-up cases, showed no content) and on this Mac's real ones: 0 found in 2,077 answers, none unreadable, reaching back only to 23 December, 10:53. `look-back.ps1` was not tried, there is no PowerShell here.
- A private file with a harmless name is only found if it begins like a private key.
- The line for the gate version was tried on this Mac (macOS form). The Windows form was not tried.
