# Glossary of the Android app (en / de)

One word per concept in `values/` and `values-de/`. German follows the terminal dashboard's labels (`🖥️terminal/🌐️labels/🦀️.rs`); counts are occurrences there.

| Concept | English | German | Never | Why |
|---|---|---|---|---|
| node, machine | machine | Rechner | Maschine, Knoten | terminal: Rechner 2, Maschine 0 |
| fleet worker (the role that runs jobs) | worker | Worker | Arbeiter, Arbeitsstation | terminal: Worker 11, the others 2 each |
| task (daemon) | task | Aufgabe | Auftrag, Task | terminal: Aufgabe 56 |
| job (fleet queue) | job | Auftrag | Job, Aufgabe | keeps it apart from task |
| prompt (text for an agent) | prompt | Prompt | Auftrag | Auftrag means job |
| stalled (run without progress) | stalled | Stillstand | Hänger, blockiert | terminal: fleet_worker_recent |
| blocker | blocker | Blocker (plural Blocker) | Blockade, Blockierung | no terminal label; already used by app and settings |
| discovering commands | discovering | „Befehle werden gesucht…“, verb suchen | ermitteln, erkennen, einlesen | terminal: suchen in all states but one |
| claim | claim | Beanspruchung | Anspruch, Reservierung | terminal: title_claims |
| agent session | agent session | Agentensitzung | Agent-Session | terminal: title_agents |
| daemon | daemon (first mention: task daemon) | Dienst (first mention: Aufgabendienst, Hintergrunddienst) | Daemon | terminal: Dienst 21, Daemon 0 |
| command registry | command registry | Befehlsverzeichnis | Register | settings already uses it |
| command | command | Befehl | Kommando | terminal |
| launcher (tab and screen) | Commands | Befehle | Starter | terminal: title_commands |
| fleet | fleet | Flotte | | terminal |
| workspace | workspace | Arbeitsbereich | Workspace | terminal |
| ticket, goal | ticket, goal | Ticket, Ziel | | terminal |
| console (gateway on a machine) | console | Konsole | | mobile only |
| stop / kill / restart / cancel | stop / kill / restart / cancel | stoppen / beenden / neu starten / abbrechen | | terminal: local_* |
| refresh, settings | refresh, settings | aktualisieren, Einstellungen | | terminal |

Address the user as „du“ (the app already does).

Errors: show `describe(failure)` (kit), never a raw exception or HTTP text as the message; the raw text is only a detail line.
