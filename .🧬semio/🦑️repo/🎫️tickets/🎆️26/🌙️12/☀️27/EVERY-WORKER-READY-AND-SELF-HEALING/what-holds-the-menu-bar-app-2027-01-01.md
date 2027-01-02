# 👷️ What holds the menu bar app on 16 Macs

1 January 2027, 18:40. Read in the source and in the Macs' published ready records. Nothing was changed or asked on a Mac.

**This hold does not wait for somebody to answer a window.** (Whether a permission window of another kind is open on a Mac is not known; an old page names one on m01 and m16.) The stage `worker-status` is held by our own file `📚️library/🏗️build/✋️holds/🔣️holds.json`. It holds the stage on every fleet Mac until the Mac's name stands in the list `released`, and that list is empty. The words "the macOS grant of the machine is not settled" are the reason written there once for all. They are not a measurement of the single Mac.

**Which permission is meant.** The file and its schema do not name it. An older page of ours (`SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS`) names, for the fleet's programs: System Settings → Privacy & Security → Files and Folders → **Documents Folder** and **Network Volumes**, for `SemioFleetHost`, `sshd-keygen-wrapper` and `repo`. That this is the one meant here is **inferred**. Whether it is already given on a Mac is published nowhere.

**On which Macs the record names the hold** (16): m02, m03, m06, m07, m08, m10, m11, m13, m14, m15, m16, m17, m18, m20, m21, m22. The record of m13 is nine days old. The other five, m01, m04, m05, m12, m19, have records from before the field existed or are silent (10 to 24 days old). **By the file all 21 are held.**

**What the hold stops, and what not.** It stops the automatic setting up of the app. "A person's explicit command is never held" (schema). An app set up earlier may still run there; no record says so.

**The one sentence for a person at the Mac.** To be given only when the user wants it, since it alone does not lift the hold:

- English: "Please open System Settings → Privacy & Security → Files and Folders and switch on Documents Folder and Network Volumes for each entry named SemioFleetHost, sshd-keygen-wrapper or repo; if none is listed, change nothing and tell us."
- Deutsch: „Bitte öffne Systemeinstellungen → Datenschutz & Sicherheit → Dateien und Ordner und schalte bei jedem Eintrag SemioFleetHost, sshd-keygen-wrapper oder repo den Ordner „Dokumente“ und „Netzwerk-Volumes“ ein; steht keiner davon dort, ändere nichts und sag uns Bescheid."

**What is then still needed: the user's decision.** Somebody must enter the Mac's name under `worker-status` → `released`. That reaches all Macs through live. Nobody of us does it without the user's yes. It is separate from `native` and `self-reinstall`, which stay held.

**The question for the user is therefore:** may the menu bar app be released on one Mac first, and on which?

**Added 19:50: the app's service does run on g1-m21.** The memory guard there ended `📜️script.ts serve --client …/SemioWorkerStatus…` at 19:38:44 and 19:44:34 by its record (`memory.json`, `lastAlarms`), with a new process number the second time, so it starts itself again. So an app set up earlier is there, in spite of the hold. Whether its symbol shows in the menu bar is not recorded. Other Macs: not searched.
