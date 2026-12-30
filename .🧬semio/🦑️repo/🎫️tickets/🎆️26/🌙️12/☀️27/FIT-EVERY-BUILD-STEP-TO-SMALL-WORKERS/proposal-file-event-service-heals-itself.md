# 🩹 Machines restart an oversized file event service by themselves (29 December, 15:20; second version)

**This replaces the version of 13:15: the self-healing is already built. It only lacks your permission.**

**Kurz auf Deutsch:** Die Selbstheilung gibt es schon. Unser Speicherwächter sieht auf jedem Mac alle fünf Minuten nach, ob `fseventsd` zu groß ist, und versucht ihn neu zu starten. macOS lehnt das ab, weil die Erlaubnis fehlt. Es fehlt genau eine Zeile je Maschine. Vorher bitte einmal von Hand auf g1-m10 probieren, ob ein Neustart überhaupt hilft.

## What is there
- Our memory guard (the "warden") looks every 5 minutes at `fseventsd` and three Spotlight services. Above **4 GB** it tries `sudo -n /usr/bin/killall <service>`, at most once an hour. It never asks for a password: without permission it is simply refused.
- State at 15:14, from the machines' own reports: hub `fseventsd` 21.5 GB "refused" and `mds_stores` 9.2 GB "refused"; g1-m10 `fseventsd` 19.5 GB "refused". No other reporting machine is above 4 GB; g1-m02 is at 2.1 GB and growing.

## Step 1: try it once by hand, on g1-m10
**Nobody has shown yet that a restart cures it.** On that machine, with its password (details in `for-the-user-restart-2026-12-29.md`, A2):
```bash
sudo killall fseventsd
```
Then the main session measures size and lost changes.

## Step 2: if it helps, one line per machine
It allows your account exactly this one command without a password, nothing else:
```bash
echo 'ueli ALL=(root) NOPASSWD: /usr/bin/killall fseventsd' | sudo tee /private/tmp/semio-fseventsd >/dev/null && sudo visudo -cf /private/tmp/semio-fseventsd && sudo install -m 0440 -o root -g wheel /private/tmp/semio-fseventsd /etc/sudoers.d/semio-fseventsd
```
It checks the line before it puts it in place. Not tried here. From then on the guard does the rest within five minutes.
**Way back:**
```bash
sudo rm /etc/sudoers.d/semio-fseventsd
```

## What to weigh
- **Every program under your account** could then restart this one service at any time. The harm it can do with it: file events pause for a moment. It gives no other right.
- The guard restarts at most once an hour. If the service grows back quickly, it would be restarted every hour; that treats the illness, not the cause.
- A system job with a fixed rule of its own (my first version) would give no program any right, but it would have to be built and installed. **Recommendation: the one line**, because everything else exists and is tested.
- Spotlight's `mds_stores` can be allowed the same way later; I would first take the project folder out of Spotlight.

## Beside it
A mounted image without the two marker files makes this service write down every change in it. On the hub six of seven of our images have both. The seventh is a left-over test image in `trash-pool-2-e6927f` (it waits for your word anyway).
