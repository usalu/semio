ready: precheck/conflicts.py now simulates chains on live (chain-conflict:<path>@<stage id>, chain-no-base:...); backup conflicts.before-chain-sim.py; fixture precheck/🧪️chain-fixture/run.sh PASS; full queue 73s (was 88s).

## Method
For a chain-base path the stage's ancestor (running or via after) with same-path tree = base is the predecessor; recurse to the root (base not a chain base), merge root change onto live with git merge-file, then each successor onto the merged-so-far (base = predecessor tree). Merges cached by blob digests. Fixture: root stage conflicts with diverged live, successor reports chain-conflict@root; second path (non-adjacent live change) stays clean. Note git treats adjacent-line edits as conflicts.

## Newly reported lines (before OK, after at 12/05 queue, 136 lines)
```
> GVF1 ['chain-conflict:🧪️tests@1201/H450/H452']
> GI1e ['chain-conflict:🧪️tests@1201/H450/H452', 'chain-conflict:🧭️flow@1201/H474/H419']
> TY2c ['chain-conflict:🔬️gates@1203/K1d/stage', 'chain-conflict:🧭️flow@1201/H474/H419']
> US1b ['chain-conflict:🗃️unit-cache@1204/RS8/N5b']
> H445A0i ['chain-conflict:🧬️schema@1204/LS1/stage', 'chain-conflict:🧬️schema@1201/H404/H397', 'chain-no-base:🚉️land@1201/H423/H419-schema', 'chain-conflict:🧪️tests@1201/H450/H452', 'chain-conflict:🧭️flow@1201/H474/H419']
> H447d ['chain-conflict:🧮️units@H447d']
> G1f ['chain-conflict:💾️store@1204/RS15/LS1c', 'chain-conflict:🚦️queue@1204/LS1/stage', 'chain-conflict:🗓️scheduler@1204/LS1/stage', 'chain-conflict:🧬️schema@1204/LS1/stage']
> SA1e ['chain-conflict:📖️help@SA1e']
> A1d ['chain-conflict:📏️decision@A1d', 'chain-conflict:💾️store@1204/RS15/LS1c', 'chain-conflict:🚦️queue@1204/LS1/stage', 'chain-conflict:🗓️scheduler@1204/LS1/stage', 'chain-conflict:🧬️schema@1204/LS1/stage']
> J1b ['chain-conflict:🧩️component-pass@J1b']
> F2b1b ['chain-conflict:🚪️open-space@1201/H404/H388', 'conflict:🛂️descriptor-emission', 'conflict:🦀️rust', 'chain-conflict:🧵️retained-command@1201/H432/H388', 'conflict:🧪️tests', 'conflict:📐️surface-lane']
> J2c ['chain-conflict:🧩️component-pass@J1b']
> FS1b ['chain-no-base:🚉️land@1201/H423/H419-schema']
> N2d ['chain-conflict:🗓️scheduler@1204/LS1/stage', 'chain-conflict:🚦️queue@1204/LS1/stage']
> SC1b ['chain-conflict:🧬️schema@1204/LS1/stage']
> H448a8 ['chain-conflict:🧪️tests@1201/H450/H452', 'conflict:🚒️edit-health', 'conflict:🧪️tests']
> A2e ['chain-conflict:🎟️admission@A2e']
> N3c ['chain-no-base:🧬️schema@1203/LND/L13']
> MM1a ['chain-conflict:📏️decision@A1d']
> MM2a ['chain-conflict:🎟️admission@A2e']
> MM2b ['chain-conflict:🧩️component-pass@J1b']
> MM2c ['chain-conflict:🎟️admission@A2e', 'chain-conflict:🧩️component-pass@J1b']
> MM1e3 ['chain-conflict:📏️decision@A1d']
> MM1c-a2 ['chain-conflict:📏️decision@A1d', 'chain-conflict:🎫️gate@MM1c-a2']
> FV2c ['chain-conflict:🌐️remote@FV2c']
> SC3s3 ['chain-conflict:🧪️tests@SC3s3']
> HR2b2 ['chain-conflict:📏️decision@A1d', 'chain-conflict:🎫️gate@MM1c-a2']
> HR2b4 ['chain-conflict:💾️store@1204/RS15/LS1c', 'chain-conflict:🗓️scheduler@1204/LS1/stage', 'chain-conflict:📏️decision@A1d']
> JH2a ['chain-conflict:🎫️gate@MM1c-a2']
> JH2b ['chain-conflict:🎫️gate@MM1c-a2', 'chain-conflict:📏️decision@A1d', 'chain-conflict:🗓️scheduler@1204/LS1/stage', 'chain-conflict:🧬️schema@1204/LS1/stage']
> FX1a ['chain-conflict:🧭️replica@FX1a']
> MM1g-a ['chain-conflict:🎫️gate@MM1c-a2', 'chain-conflict:📏️decision@A1d']
> python3 ../precheck/conflicts.new.py queue.txt 200   8.34s user 16.13s system 33% cpu 1:13.10 total
```
Unchanged before lines with conflicts: see ticket 🗑️generated/PC1/before.txt. Host-capacity chain: A1d, MM1a, MM1e3, MM1c-a2, HR2b2, JH2a/b, MM1g-a report chain-conflict decision@A1d / gate@MM1c-a2 (root bases predate live exclusiveKey change; RS35 rebasing, lines may change). Some chain-conflict@<self> entries mean the stage's own change collides with the predecessor merged onto live, not just the root.

## Proposal for the restage brief
Add an addendum: a stage that chains on a predecessor (after list) is only restage-ready when conflicts.py prints OK for it; chain-conflict:<path>@<id> names the stage that must be restaged first (the id at which the simulated merge fails), so restage in chain order starting at that id, rerun the precheck after each restage, and never land a successor while any ancestor still reports conflict or chain-conflict. Drop chain bases only by restaging the root against live, not by editing the successor.
