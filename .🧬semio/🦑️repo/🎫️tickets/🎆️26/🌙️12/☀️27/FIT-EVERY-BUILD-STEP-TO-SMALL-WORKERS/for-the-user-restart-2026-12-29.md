# 🔁️ Restart on the hub: what, when, and how (29 December, 13:00)

**Recommendation:** at noon restart **only the service `fseventsd`** (one command, about a minute; the workers keep the store); restart the **whole hub** only if that does not help, and then **pause the healers first**, because the workers are without the store for about half an hour or more.

**Empfehlung:** Mittags **nur den Dienst `fseventsd`** neu starten (ein Befehl, etwa eine Minute, die Arbeiter behalten den Speicher). Den **ganzen Hub** nur, wenn das nicht hilft, und dann **zuerst die Healer anhalten**: Die Arbeiter sind dann rund eine halbe Stunde oder länger ohne Speicher.

## Why now / Warum jetzt
- `fseventsd` takes **15 GB** of the hub's 32 (10:51, `top`; 6.4 GB of it compressed or swapped out). Our earlier figures, 5.5 to 7.5 GB, counted only the part that lay in memory at that moment. / Der Dienst belegt **15 GB** von 32; unsere früheren 5,5 bis 7,5 GB zählten nur den gerade im Speicher liegenden Teil.
- With it the swap is nearly full (8.6 of 10 GB at 10:26), and workers lost the store for minutes this morning (main session: likely the consequence, not proven).
- It also loses file changes without saying so.
- **A second system service does the same:** `nesessionmanager` takes 7.6 GB (12:01, nearly all compressed). Together with `fseventsd` (16 GB at 12:02) that is **24 of 32 GB** for two services of macOS. Since noon our own queue has been letting almost nothing through because of it. / **Ein zweiter Systemdienst tut dasselbe:** `nesessionmanager` belegt 7,6 GB. Zusammen sind das **24 von 32 GB**; unsere Warteschlange lässt deshalb kaum noch etwas durch.
- Both have been this large before: `fseventsd` 27 GB on 20 December, `nesessionmanager` 11 GB on 24 December.

**In this order / In dieser Reihenfolge:** first A, `fseventsd` alone. If the memory stays tight after it, B, the whole hub: that is the only clean way for both. **Never restart `nesessionmanager` alone**: that is what cut the fleet off for 18 minutes on 24 December.

## First, a small thing with perhaps the largest effect / Zuerst eine Kleinigkeit mit vielleicht der größten Wirkung
The hub offers the store to all workers through `nfsd`, and that runs with **8 threads, the default, which is also its maximum**: for 18 machines and 5.7 billion requests since 24 December. **Measured over one minute at 12:19:** on average 12 of 18 workers had requests lying there unread, 17 at the peak, while `nfsd` used only 45 % of one core. So the eight threads do not compute, they wait. A worker's sign of life took up to 112 seconds from being written to arriving. If the eight wait, for instance for a disk that is busy swapping, the store stands still for everybody at once. **That may be the reason why workers lost the store this morning** (inferred; not proven).
/ Der Hub gibt den Speicher über `nfsd` an alle Arbeiter, mit **8 Threads (Voreinstellung und zugleich Höchstzahl)** für 18 Rechner. **Um 12:19 eine Minute lang gemessen:** Im Mittel warteten bei 12 von 18 Arbeitern ungelesene Anfragen, während `nfsd` nur 45 % eines Kerns brauchte. Die acht Threads rechnen also nicht, sie warten. Warten diese acht, steht der Speicher für alle still. **Das könnte erklären, warum heute Morgen Arbeiter den Speicher verloren** (geschlossen, nicht bewiesen).

One line in `/etc/nfs.conf`, with your password. It goes into the block our own setup keeps there, in exactly the wording the setup will use from now on (stage `hub-nfs-threads-stage`): so nothing contradicts and there is nothing to delete later. Running it twice does no harm. The second command tells the running service to read it, without a restart:
```bash
sudo perl -0pi -e 's/^(nfs\.server\.mount\.port = 892\n)(?!nfs\.server\.nfsd_threads)/$1nfs.server.nfsd_threads = 32\n/m' /etc/nfs.conf
```
```bash
sudo nfsd update
```
Did it take? (now 8)
```bash
sysctl vfs.generic.nfs.server.nfsd_thread_max vfs.generic.nfs.server.nfsd_thread_count
```
If it still says 8, the change only takes effect with a restart of `nfsd` or of the hub: then leave it for B. Way back: delete the line, `sudo nfsd update`. Not tried here.

**Why 32, and when 64:** 32 is about two for each machine, a start and not a measured value. More threads also mean more at the disk at once. We measure before, 10 and 60 minutes after: unread requests on the connections, one small read and one listing from a worker, the disk. **On to 64** if after an hour more than 5 connections on average still have unread requests while the disk is not the limit. **Back** if the worker's read has become slower.

## A. Only the service / Nur der Dienst
**First write to the main session that you are at the hub, and wait for its "now".** It stops what needs file events, and we measure the losses from before (about two minutes). / **Schreib zuerst der Hauptsitzung, dass du am Hub sitzt, und warte auf ihr „jetzt“.** Sie hält an, was Dateimeldungen braucht, und wir messen vorher die Verluste (etwa zwei Minuten).
1. After the "now", in a terminal, with your password:
```bash
sudo killall fseventsd
```
2. macOS starts it again by itself. After a minute look at its memory (column MEM, now 15G):
```bash
top -l 1 -pid $(pgrep -x fseventsd) -stats pid,mem,cmprs,time
```
3. Workers still there? (last line: ALL BACK)
```bash
python3 -I ~/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/fleet-back.py
```
4. Tell the main session that it is done. We then measure size, lost changes, sync and git: at once, after 10 minutes and after an hour.

**Helped** = under 2 GB after a minute and not growing by gigabytes within an hour. **Did not help** = B.
**Not tried yet:** nobody here has restarted this service. We expect a moment without file events, nothing else. There is a warning: on 24 December the restart of another system service (`nesessionmanager`) cut the fleet off for 18 minutes. The cure then, if workers lose the store:
```bash
sudo nfsd restart
```
**Best first try: g1-m10 (next section).** It has the same illness, and no other machine depends on it.

## A2. The same on g1-m10 / Dasselbe auf g1-m10
**What is wrong there (29 December):** `fseventsd` holds 18.4 GB, compressed part included, on a machine with 16 GB, and 9.8 GB of swap are in use (15:11; at 12:55 the service had 16.4 GB, so it grew by 2 GB in about two hours). Of 240 new files it reported 3 within 15 seconds (12:28 to 12:34). The machine warned of memory danger for minutes, and it has been swapping again since 12:51. None of the 13 other workers that report lists this service as large. / **Was dort nicht stimmt:** Der Dienst belegt 16,4 GB auf einer Maschine mit 16 GB und meldete von 240 neuen Dateien nur 3 innerhalb von 15 Sekunden.

**You, at the machine,** with its password. Tell the main session before and after; we then measure the losses again. / **Du, an der Maschine,** mit ihrem Passwort. Vorher und nachher der Hauptsitzung Bescheid geben.

**First, one command that only reads** (it may name the program that causes this; the restart wipes that evidence; not tried here): / **Zuerst ein Befehl, der nur liest** (er kann das Programm nennen, das dahintersteckt; der Neustart löscht diese Spur):
```bash
sudo lsmp -v -p $(pgrep -x fseventsd) > ~/Desktop/fseventsd-listeners.txt
```
Then the restart: / Dann der Neustart:
```bash
sudo killall fseventsd
```
Look at the size after a minute, as in A, step 2.

**Until then:** edits made on m10 should still leave the machine, only later: the sync also goes through folders and files by itself. Read in the code, the slowest case is about 6 to 7 minutes; a trial with real edits is under way (worker-readiness).

## B. The whole hub / Der ganze Hub
**The danger is real: pause the healers first.** / **Die Gefahr ist echt: zuerst die Healer anhalten.**
Every worker watches others and restarts whoever gives no sign of life for 20 minutes, or whose sync has written no health record for 10. While the store is gone they wait and do nothing (read in the text: the mount blocks). But **at the moment it comes back** they judge by old signs. Measured at the last restart of the hub, 24 December:

| Time | What |
|---|---|
| 09:15 | last sign of any healer |
| 09:36 | the hub boots |
| 10:03 | first sign again: **47 minutes** without, 27 of them after the boot |
| 10:04 to 10:16 | 11 healers start 18 restarts and resets, 6 of them **resets** |

Most hit machines that had been broken for days. But two were only cut off by the hub: g1-m02 was reset twice within 15 seconds, g1-m16 restarted twice. A reset takes a worker out of sending until it has caught up, and today many workers hold unsent work. **Do they act on all seventeen at once? They can.** Normally two healers watch each machine. But a healer whose own sign is older than ten minutes counts as absent, so right after a longer outage each one takes itself for the only one and for responsible for all. On 24 December five different healers acted on g1-m12 within three minutes. What still limits them: one lease per machine at a time, and at most 12 actions an hour for each healer.

**Before**
1. Your yes to the pause, then this (2 hours, ends by itself; it only writes 20 small files into the store). A machine that says LEFT ALONE is being worked on: repeat after 20 minutes.
```bash
python3 -I ~/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/healer-pause.py apply 2 g1-m01 g1-m02 g1-m03 g1-m04 g1-m05 g1-m06 g1-m07 g1-m08 g1-m10 g1-m11 g1-m12 g1-m13 g1-m14 g1-m15 g1-m16 g1-m17 g1-m18 g1-m20 g1-m21 g1-m22 --write
```
2. The main session confirms: candidate's build ended, class test ended, no landing, all sessions have written down where they are.
3. Restart from the Apple menu. No password is needed afterwards: the disk is not encrypted by FileVault and the login is automatic (checked).

**After**, in this order. Count on half an hour until all are back; above 47 minutes something is wrong.
1. The store is offered again:
```bash
showmount -e localhost
```
2. Our services run: `replica`, `mesh`, `relay` and `worker-status` each with a number in front (`compact` has none, that is right):
```bash
launchctl list | grep tech.semio
```
3. The workers are back:
```bash
python3 -I ~/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/fleet-back.py
```
4. Cache, scheduler and memory answer:
```bash
repo capacity status
```
```bash
repo fleet status
```
5. Swap (should be near 0):
```bash
sysctl vm.swapusage
```
6. When step 3 says ALL BACK, wait 15 minutes, then let the healers go again (or let the two hours run out):
```bash
python3 -I ~/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/healer-pause.py release
```
7. Open the Claude app and write one word to the main session. None of our sessions goes on by itself. It then measures the lost changes: `file-events/both.py`, one minute.

**If workers stay away:** `sudo nfsd restart`, then look again. A worker that still hangs after that needs a person or its own restart; do not restart several at once.

**What we lose with B:** every running build and test on the hub; what stands in the five sessions' scratch folders below `/private/tmp` (macOS empties it at the start); what the services hold only in memory, so graph and cache are slow for a while. The workers go on with what needs no store, the rest waits. **With A we lose nothing we know of.**

## What feeds the second service / Was den zweiten Dienst wachsen lässt
It has run since 24 December, 10:01, and grown by about 1.5 GB a day; the time before it was the same (11 GB in 7 days). Every network connection on the hub passes the filter of **Cisco Secure Client** (Socket Filter Extension, switched on), and this service handles each of them. Counted at noon: about 1,100 new ones in 5 minutes, 6 of 10 from our `bun` programs to the workers, others from Python, ssh and RustDesk. That would be about 5 KB left behind for each connection (calculated; that the connections are the cause is likely, not proven).
**Your decision, not urgent:** does the hub need Cisco Secure Client at all? Without its filter this growth would probably stop. System Settings > General > Login Items & Extensions > Network Extensions. Not in the middle of work: switching it off may cut connections for a moment, so best together with a restart of the hub. From our side: fewer, longer-lived connections to the workers.

## Half-closed connections at `nfsd` / Halb geschlossene Verbindungen
103 at 12:05, 74 at 12:12 (state CLOSE_WAIT: the worker has hung up, `nfsd` has not yet let go). So the number went down by itself in these minutes; since 12:10 it is written down every minute. Most at 12:10: g1-m18 and g1-m15 with 9 each, m16 with 7; m01 6, m06 4, **m08 none**. So it does not point to the machines that lost the store. It shows that workers have dialled in anew several times, probably after a stall. On 24 December only the restart of `nfsd` brought the workers back; whether it also cleared such connections nobody wrote down.

## What we do not know / Was wir nicht wissen
- **Is one slow listener the reason?** An idea: the service keeps events for a program that never takes them. Tried on git's own daemon (13:46): ended the regular way, and the service stayed at 18 GB. So it is not that one. A full list of listeners needs an administrator's right.
- **Why the service grows.** In the one hour measured minute by minute (05:55 to 06:54) the part in memory grew by about 950 MB an hour. It did not go with the watchers opened in that minute (correlation 0.2). The number of files changed was not measured, so that half of the question is open. A curve of the full size runs since 10:52.
- So it may grow again after either restart. The curve will tell, and lost changes too.
- The pause was tried against the healer's own lease rule on an invented store, not yet on the fleet. The hub itself cannot be paused with it; healers have ordered no restart of the hub's sync in the records looked at.

*Read:* healer, mount options, watchdog (the workers' own watchdog checks nothing in the store, so it restarts no machine because of this). *Measured:* the table of 24 December from the healers' own records, the memory, the login settings.
