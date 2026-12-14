# What a person has to do on the machines that do not answer (written 13 December 2026, 06:00; corrected 07:00 by MSH, see result-msh.md)

For someone who does not know our words. Every command below was read against the program text on 13 December; nothing was run on these machines. Nothing in this file is a secret (no keys, no passwords).

## Words you need

- worker: one of the Macs/PCs named g1-m02 ... g1-m19. g1-server is the central Mac.
- the store: the shared folder of g1-server that all workers read (`/Users/Shared/semio-store`, on workers it is mounted from g1-server).
- boot program: a small program on each worker that starts and updates the real program. It sits in a folder called `entry` (macOS: `~/Library/Application Support/semio/fleet/entry`, Linux: `~/.local/share/semio/fleet/entry`, Windows: `%LOCALAPPDATA%\semio\fleet\entry`).
- the answer test: on g1-server, `mesh call <machine> status` (see "Check that it worked"). A machine that answers is reachable; a machine that does not is "not in the roster".

## Who can do what from far away

- Everything below that is a typed command can be done remotely by one person who already has a terminal on that worker (ssh or screen sharing) logged in as the account that runs the replica (the account whose home folder contains `Documents/semio`). I could not check from here how each machine is reached; if there is no terminal access, the person must sit at the machine.
- Needs someone at the machine (screen and keyboard, or a physical power button): m04 and m19 if they are switched off, m05 (the OpenSSH server feature must be installed, Step C), m17 if a permission prompt is on its screen.

## Step A. Machines m02, m07, m10, m11, m13, m16, m18 (macOS): install the boot program

What is wrong: these machines run, but their boot program is too old to start the part that lets g1-server talk to them. They show "not in the roster". After this step they join and g1-server can update and restart them by itself, so it is the last visit.

Do on each machine, in a terminal, as the replica account (copy the whole block):

```
RT="$(command -v node || command -v bun)"
ENTRY="$HOME/Library/Application Support/semio/fleet/entry"
STORE="$("$RT" -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).store)' "$ENTRY/entry.json")"
SRC="$(ls -d "$STORE"/v1/bootstrap/code/215251eab0ba3ba415ec0794f0084b6cff4abe9bbc4c17d71f1178a9d8c3420a/files/*/*/*/*/*/*/*entry)"
"$RT" "$SRC"/*.mjs install --worktree "$(cat "$ENTRY/worktree")" --store "$STORE"
```

Expected result, printed once as one line: `{"action":"installed","version":36,...}`. If the machine already has it: `{"action":"current",...}`, also fine. Takes a few seconds (the program tests itself first).
Not fine: `refused-selftest`, `refused-downgrade`, `refused-foreign`, `refused-incomplete`: nothing was changed; send the line unchanged to the coordinator.
The digest `215251eab0ba...` is the boot program the store pins today (boot 36). If someone has published a newer one, read the current one with `cat /Users/Shared/semio-store/v1/bootstrap/event-pins.json` on g1-server and replace the digest; the line with the highest number is the current one.

Then restart the service so it uses it (macOS):
```
launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica
```
Expected: no output; takes up to 2 minutes (the old process must exit first).

Check that it worked (on the machine): `"$RT" "$ENTRY/boot.mjs" verify` prints `{"ok":true,"problems":[]}`. On g1-server, 1 to 5 minutes later: the "answer test" returns JSON with `"ok":true` and `bootVersion` 36 (before: `peer-unreachable ... not in the roster`). If there is still no answer after 15 minutes, report the machine and the output of `"$RT" "$ENTRY/boot.mjs" state`.

## Step B. m04 (Linux) and m19 (macOS): are they on, are they on the network

Last sign of life: about 4.4 days before this file was written (their last report to the store is dated 8 or 9 December). Not in the roster.
1. At the machine: is it powered on, not asleep, logged in? Switch on or wake it (this is the part that needs a person at the machine).
2. Is the network up? Open any web page, or run `ping -c 3 192.168.178.70` (g1-server's address on the store mount). Expected: replies. No reply: fix network/wifi first.
3. Is the store mounted? macOS: `ls /Users/Shared/semio-store/v1 | head -3` (Linux: use the path in `store` of `entry.json`). Expected: a list of folders within a few seconds. If it hangs, the mount is stuck: restart the machine.
4. Then do Step A for m19 (macOS block above) and the Linux block below for m04. Time: 5 to 10 minutes.
Linux m04 (replace the first three lines of the macOS block; the rest is the same):
```
RT="$(command -v node || command -v bun)"
ENTRY="$HOME/.local/share/semio/fleet/entry"
```
and restart with `systemctl --user restart semio-fleet-replica`. Check with `systemctl --user is-active semio-fleet-replica` (expected: `active`).
m19 also shares a host name with m03; after it is back, tell the coordinator (the command `repo fleet hostname apply` was planned for it; I could not verify its flags here, so do not run it without the coordinator).
Seen working: the answer test from g1-server returns `"ok":true`.

## Step C. m05 (Windows): the machine runs, but nobody can log in to it

Facts, read from the files of the fleet, not guessed: m05 sits in the office network (its address is 192.168.178.65, the same range as g1-server), so the network is not the cause. Its own report says: "No sshd found on windows (looked for C:\Windows\System32\OpenSSH\sshd.exe, C:\Program Files\OpenSSH\sshd.exe)" and its mesh service state is "unsupported" with no sshd process. So the cause is one missing program: Windows ships the OpenSSH client (`ssh.exe`, which is why m05 can log in to others) but the OpenSSH server (`sshd.exe`) is an optional Windows feature that is not installed. The scheduled task and the second address 192.168.32.1 (a virtual adapter of the machine, not a second network) are not the cause; the second address is only noise and boot 37 stops publishing such addresses.

Do this at the machine, once, in PowerShell started as administrator (right click, "Run as administrator"; needs internet for Windows Update):
1. Check: `Get-WindowsCapability -Online | Where-Object Name -like 'OpenSSH.Server*'`. Expected: `State : NotPresent`.
2. Install: `Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0`. Takes 1 to 3 minutes. Expected: `RestartNeeded : False`. (Same thing by click: Settings, System, Optional features, Add an optional feature, "OpenSSH Server".)
3. Verify the file: `Test-Path C:\Windows\System32\OpenSSH\sshd.exe`. Expected: `True`.
4. Do NOT start or enable the Windows service called "OpenSSH SSH Server" (port 22): the fleet runs its own login service on port 22977 from a scheduled task and needs nothing else from it.
5. Allow the fleet port: `New-NetFirewallRule -DisplayName "semio-fleet-mesh" -Direction Inbound -Protocol TCP -LocalPort 22977 -Action Allow -Profile Private,Domain -RemoteAddress LocalSubnet`. Only machines of the same network can then reach the port. If `Get-NetConnectionProfile` shows `NetworkCategory : Public` for the office network, the rule does not apply; report that instead of widening the rule.
6. Wait one to two minutes; the fleet's program notices the file by itself, creates the task `semio-fleet-mesh` and starts it (the task also starts at every logon, so the user must be logged in). Check: `schtasks /Query /TN semio-fleet-mesh /FO LIST` shows `Status: Running`, and `Get-NetTCPConnection -LocalPort 22977 -State Listen` shows one line.
7. From g1-server (or ask the person at g1-server): the answer test of the fleet for g1-m05 returns `"ok":true`. If it still does not after 10 minutes, send the text of `%LOCALAPPDATA%\semio\fleet\mesh\service.log`.
Who can do it: nobody remotely (no login service there yet); a person at the machine, or at the keyboard of a remote desktop, 5 minutes. Not verified by me: the PowerShell lines are the standard Windows commands, not run here.

If the machine still lacks the fleet's boot program (the check `Test-Path "$env:LOCALAPPDATA\semio\fleet\entry\entry.json"` says False), do the install below as well.
Step A for Windows (PowerShell):
```
$e="$env:LOCALAPPDATA\semio\fleet\entry"; $s=(Get-Content "$e\entry.json" | ConvertFrom-Json).store
$src=(Get-ChildItem -Directory "$s\v1\bootstrap\code\215251eab0ba3ba415ec0794f0084b6cff4abe9bbc4c17d71f1178a9d8c3420a\files\*\*\*\*\*\*\*entry").FullName
node.exe "$src\$((Get-ChildItem "$src\*.mjs").Name)" install --worktree (Get-Content "$e\worktree") --store $s
schtasks /End /TN semio-fleet-replica; schtasks /Run /TN semio-fleet-replica
```
Expected result: `{"action":"installed"...}` or `current`. Takes a minute. Seen working: the answer test from g1-server returns `"ok":true`.

## Step D. m17 (macOS): NO LONGER NEEDED (07:00)

At 06:50 `mesh call g1-m17 status` answers with `blocked: null`, 23 GiB free and a running daemon: the `daemon.lock` read returns again. Nothing to do unless `blocked` comes back; then use the text below.

Fact (g1-server status call): `blocked: path .cache/f/daemon.lock, kind file, step boot, reason no answer within 25 s (a blocking file call?)`. The machine reads that one file and the read never returns. Two causes are possible; I could not tell which from here:
- A permission prompt waits on the screen (macOS asks "may this program access files in the Documents folder" and nobody clicked). At the screen: look for a dialog and click Allow.
- The file (or its folder) is held by iCloud Drive (the worktree lies in `Documents`, which iCloud may be syncing; the file shows a small cloud or a spinner in Finder).
At the screen, in Terminal, as the replica account:
```
cd "$(cat "$HOME/Library/Application Support/semio/fleet/entry/worktree")/.cache/f" && perl -e 'alarm 10; exec @ARGV' head -c 1 daemon.lock > /dev/null; echo "exit $?"
```
Expected: `exit 0` at once. `exit 142` (after 10 s) means that reading the file really blocks. Then:
1. Look for a permission dialog on every screen and desktop, and click Allow.
2. In Finder, open the folder `semio` in Documents. If it or the file shows a cloud icon, right-click the folder `semio` and choose "Keep Downloaded" (older macOS: "Download Now"). Wait until the cloud icons are gone; with a full project this can take an hour.
3. Restart the Mac and run the check above again.
Do NOT switch off "Desktop and Documents Folders" in the iCloud settings: macOS can then leave the files in iCloud only, and the project folder disappears from Documents on this Mac. If steps 1 to 3 don't help, report the result and change nothing else.
Time: 5 to 15 minutes, plus the download.
Seen working: the `blocked` line is gone from `mesh call g1-m17 status` and `disk` has numbers (right now it has none).
This needs someone at the screen (a prompt cannot be clicked remotely without screen sharing).

## Summary of who does what

| Machine | What | Remote possible | At the machine |
|---|---|---|---|
| m02 m07 m10 m11 m13 m16 m18 | Step A | yes, with a terminal | no |
| m04, m19 | Step B (power, network, then Step A) | only if already on | if switched off |
| m05 | Step C | no: a person at the machine installs the OpenSSH server feature (5 minutes) | likely, one step |
| m17 | none (answers, not blocked since 06:50) | | |
| m01 m03 m12 m14 m17 | none (they answer, disk above 16 GiB) | | |
| m06 m08 m15 | disk: 5.6, 6.4 and 3.6 GiB free, build images 51 to 66 GiB; no allowed remote verb frees images (`collect` is census-only for them, `repo fleet collect` is not served by retired workers). A person on the machine runs `repo cache gc` for the build images, or the coordinator decides to lift them | yes, with a terminal | no |
| m11 | not in the roster, 3.2 GiB free, stage repo-mcp stopped by the disk guard: Step A, then the person frees disk as for m06 | yes, with a terminal | no |
| m16 | not in the roster, 0.5 GiB free: Step A plus freeing disk as for m06 | yes, with a terminal | no |

## M06 (13 Dec, 17:45): daemon down with a hung boot shim
- m06 came back by itself at about 17:40 (see result-m06.md); no action needed now.
- If a machine has a fresh `replicaPid` but a frozen boot state: on the machine run `tail -n 3 "$HOME/Library/Application Support/semio/fleet/entry/shim.txt"` (from boot 39 on the same line is `status` boot.shim); if the last line is "attaching the detached cache images", run `hdiutil info | head -40`, detach the wedged image (`hdiutil detach -force <dev>`), then `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`. Boot 39 bounds that step by itself (180 s).
