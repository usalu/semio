# 🛡️ One owner for remote sessions: the warden (decided 31 December, 14:55)

Answers `relay-review-2026-12-31.md`. Direct and live stay OFF until everything under "Before switching on" is shown by a test. Written, not built.

## The fault below findings 1 to 5, 9 and 10
Today the process that serves ONE CONNECTION owns the sessions. Connections end, sessions do not. So the limits, the person's switch and the retries end with the connection.

## Decision
One long-lived process per checkout, the **warden**, is the only one that holds the session host. `serve` (live) and `once` (direct) become thin messengers: they check the shape of a line, pass it on, pass answers back, and own nothing.

| Rule | How it holds |
|---|---|
| No warden, no start | a start is admitted only by a living warden that has taken stock of all sessions; no answer to `list` means no start |
| The limit holds | the warden ends a session at its time, whoever is connected; it restarts through the system's own service way or by the next messenger, and takes stock before it admits anything |
| Unknown is not gone | a start or stop without an answer keeps its reservation; the warden looks for it by our own label, adopts or ends it, never repeats a start |
| A stop is a fact, not a wish | recorded as done only when the session is gone; else tried again with growing pauses and shown to the person as "could not be ended" |
| Damaged means closed | an unreadable permission, switch, ownership or presence record: no start, the session named in it is ended and shown; records are written whole (temporary file, then rename) |
| Nothing runs late | every request carries an absolute end; expired ones are dropped with an answer, also after a reboot |
| One id, one effect | the warden keeps finished ids as long as a request may live, and answers a second one with the first result |
| Bounded | connections, queues, record size, task text; a refused request is recorded without its text |

## The person at the Mac wins
- The warden itself shows the notice: who, from which machine, which session, since when; buttons "End sessions" and "Switch remote control off"; English and German.
- No shown notice, no start. A notice that dies or is closed without a choice comes back once; if it cannot, all remote sessions end.
- macOS `osascript`, Linux `zenity` or `kdialog`, Windows a system PowerShell window; texts are passed as arguments, never put into a script. No window possible (service session, nobody signed in): refused, and the dashboard says so.
- "End" also closes the connections and keeps that caller out until the person allows it again.
- `shown` proves that the window stands, not that somebody looks. The page of the machine says this.

## What remote callers may start
- **Coding agents only.** A plain terminal from elsewhere is a login shell with the rights of that person; it is refused. Plain terminals exist on one's own machine only. The refusal text no longer recommends `full` for it.
- The agent is started by its exact program path and an argument list, never by typing words into a shell. If the session server cannot do that, the adapter refuses; it does not quote its way around.
- Model names: `^[A-Za-z0-9][A-Za-z0-9._:/-]{0,127}$`. No control characters in any word. Folders: absolute, resolved once, and exactly that folder is used.
- The permission is compared with the key the transport checked, not with a name.

## What cannot be fixed, and is said before anybody allows it
A program inside an agent session runs with the account of that person. It can change the permission file and the switch. So the permission text says: "This gives <machine> the use of your account through an agent." If permission or switch change while a remote session is open, the warden ends all remote sessions and shows why.
A changed dashboard can answer its own confirmation. It guards against slips, not against malice. The schema text is corrected.

## Records
Machine, user as stated, command, time, result; the task text of admitted requests. Of keys only the length, no names. No screen anywhere, also not in the session server's own log: to be shown for `server.log`.

## Before switching on
1. Tests, language-neutral, red on the present text: each row of the table; warden killed in the middle of start and of stop; damaged records; an expired request after a restart; no window possible; control characters in every text field.
2. Two simulated machines, then one real one with its person there.
3. Direct: finding A (a single call is always refused). Live: B (user name) and C (a mesh client that streams).
4. The main session's word, and the permission written by the person of each machine.

## State 31 December, about 15:10: core written, not compiled
Stage `~/.local/share/semio/agent-relay-one-owner-stage` (24 files, comes after the contracts). An independent Python check decides 38 admission and 30 warden cases like the fixture; the Rust has never run.

Open before switching on, besides the list above:
1. **Who keeps the warden alive.** Killed with nobody following, no limit holds. Started over ssh it has no desktop, so it refuses every start (the safe side). Both point to one answer: the warden runs as a service of the signed-in person (launchd agent, systemd user unit, Windows task at sign-in). Installing it is part of the step by which the person allows remote control on that Mac, never done from elsewhere. Without it: no start.
2. A killed warden leaves its window standing with dead buttons. The window must end with its warden.
3. The agent is still typed into a shell by the session server's adapter: start by argument list, or refuse.
4. `list` must refuse when the session server cannot be reached, never answer "none".
5. Connection and queue limits have no case. `server.log` of the session server is not examined for screen text.
6. Linux and Windows windows are written from memory: to be tried on such a machine before they count.
7. Mesh: the checked key is passed on; until then direct refuses. Dashboard: caller's key, warden's record, corrected confirmation text.
