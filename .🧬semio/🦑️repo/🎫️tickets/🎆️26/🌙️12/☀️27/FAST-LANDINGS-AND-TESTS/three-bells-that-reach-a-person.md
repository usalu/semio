# Three bells that must reach a person, even with the app closed

1 January 2027, 18:35, by worker-readiness and fast-landings. A page only: nothing is set up.

**Why.** Nearly every bell of ours wakes one Claude session. If the app is closed or the session has ended, nobody notices.

| Bell | It rings when | What the person does |
|---|---|---|
| 1. A Mac is ordered to reset | every reset order; unsecured texts may lie there (up to 5,627 on one Mac today, g1-m02) | stop it, ask whether everything there is secured |
| 2. A disk runs full | small Mac: below 2 GiB twice, one minute apart, or below 4 GiB and empty within ten minutes at this speed; quiet again above 5 GiB. Hub: below 20 GiB | make room |
| 3. The store or the sync stands still | the store does not answer for five minutes, or no running Mac at all has written a new record for ten | look at the hub |

The first is the only one that cannot be undone. A fourth can wait for a session, since a landing can be taken back: the Macs refuse live as tools.

**How sure the limits are.** The falls are measured, and the small Macs' limits chosen from them: the fastest fall today was 5.3 GiB in ten minutes, and five of nine Macs were once below 2.5 GiB, so a plain limit of 5 would ring all day. The hub's 20 GiB and the minutes are judged. One slow Mac alone takes up to twelve minutes for a record, so it must be all of them.

**What already exists.** The app `SemioWorkerStatus` in the menu bar: made for every Mac, in German and English, and it shows each machine's free disk. It reaches the person at that Mac. It has no notice yet. It runs only while somebody is logged in, and on how many Macs it runs is not known: its setting up is held on all of them by our own file `holds.json`, whose reason reads "the macOS grant of the machine is not settled" (16 of 21 report it). This hold waits for no window on the Mac: the user decides whether a Mac is released. Exactly: `what-holds-the-menu-bar-app-2027-01-01.md` in the ticket EVERY-WORKER-READY-AND-SELF-HEALING.

**Proposal, in this order.**

1. The disk notice in that app. It needs no hub, no account and no phone.
2. The reset order, in the same app on the Mac concerned. It rings at every order, since the Mac cannot see whether its texts are secured: that stands only in worker-readiness's records on the hub. Ringing only when something is unsecured would need those records in the store first.
3. The standstill: the hub writes a sign of life into the store every minute, and the app says so when it is older than ten minutes or the store is gone. So hub and Macs watch each other, and a dead watcher is noticed too. It needs the app on at least two Macs besides the hub.

**What stays open.** At night nobody is at the Macs. We found no way to a phone that does not hang on a session; that needs a service, an account and the user's yes.
