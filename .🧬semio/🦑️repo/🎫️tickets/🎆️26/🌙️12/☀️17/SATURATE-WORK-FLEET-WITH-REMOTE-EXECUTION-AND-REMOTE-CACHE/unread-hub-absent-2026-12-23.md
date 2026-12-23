# Files the saves could not read and the hub does not have (g1-m04, g1-m05, g1-m06, g1-m13)

`read` returns a file whole or answers `too-large`, so these can only be copied on their machine. Each command copies exactly the listed files into a new folder of the store and records the hashes of the originals. g1-m03 has its own page: `unread-g1-m03-hub-absent-2026-12-23.md`.

| machine | copy by hand | already gone when read | too large but the hub has the path (content not compared) |
|---|---|---|---|
| g1-m03 | 13 | 2 | 38 |
| g1-m04 | 4 | 0 | 28 |
| g1-m05 | 9 | 1 | 51 |
| g1-m06 | 5 | 0 | 30 |
| g1-m13 | 0 | 6 | 68 |

Garbled names are solved: the reply splits characters, the files are fine. The names were rebuilt from the other listings and the hub tree and 134 files read under them. One stays: `parallel-ahead.md` under ticket month `🌙️11` — the hub itself has a second folder with a broken name (`🎆️26/🌩�11`) beside the right one.

Windows: PowerShell 5 stops at 260 characters; if a path fails, use PowerShell 7 (`pwsh`).

## g1-m04: 4 files

On g1-m04 (Linux, Steam Deck), in a terminal:

```bash
rsync -a --files-from=/mnt/semio-store/rescue-g1-m04-2026-12-23/files.txt /home/deck/semio/ /mnt/semio-store/rescue-g1-m04-2026-12-23/tree/ && cd /home/deck/semio && tr "\n" "\0" < /mnt/semio-store/rescue-g1-m04-2026-12-23/files.txt | xargs -0 sha256sum > /mnt/semio-store/rescue-g1-m04-2026-12-23/sha256.txt
```

Arrives on the hub in `/Users/Shared/semio-store/rescue-g1-m04-2026-12-23`.

| bytes | path |
|---|---|
| 13186687 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component-1.txt` |
| 3565731 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component.txt` |
| 5754610 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-procedural-component-1.txt` |
| 1212054 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/shard-support.txt` |

## g1-m05: 9 files

On g1-m05 (Windows), in PowerShell; the store is drive `S:`:

```powershell
$r="S:\rescue-g1-m05-2026-12-23"; Get-Content -Encoding UTF8 "$r\files.txt" | ForEach-Object { $s=Join-Path C:\semio $_; $d=Join-Path "$r\tree" $_; New-Item -ItemType Directory -Force (Split-Path $d) | Out-Null; Copy-Item -LiteralPath $s -Destination $d; "$((Get-FileHash -LiteralPath $s).Hash)  $_" | Out-File -Append -Encoding utf8 "$r\sha256.txt" }
```

Arrives on the hub in `/Users/Shared/semio-store/rescue-g1-m05-2026-12-23`.

| bytes | path |
|---|---|
| 13186687 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component-1.txt` |
| 3565731 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component.txt` |
| 5754610 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-procedural-component-1.txt` |
| 1212054 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/shard-support.txt` |
| 1106923 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/held-at-live-2026-12-22.jsonl` |
| 1219589 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/recover/C.zip` |
| 1384059 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/restore-audit.tsv` |
| 1064552 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/restore-lost.json` |
| 1536632 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/restore-older.json` |

## g1-m06: 5 files

On g1-m06 (macOS), in Terminal:

```bash
rsync -a --files-from=/Volumes/semio-store/rescue-g1-m06-2026-12-23/files.txt /Users/ueli/Documents/semio/ /Volumes/semio-store/rescue-g1-m06-2026-12-23/tree/ && cd /Users/ueli/Documents/semio && tr "\n" "\0" < /Volumes/semio-store/rescue-g1-m06-2026-12-23/files.txt | xargs -0 shasum -a 256 > /Volumes/semio-store/rescue-g1-m06-2026-12-23/sha256.txt
```

Arrives on the hub in `/Users/Shared/semio-store/rescue-g1-m06-2026-12-23`.

| bytes | path |
|---|---|
| 13186687 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component-1.txt` |
| 3565731 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-flow-component.txt` |
| 5754610 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/semio-hub-procedural-component-1.txt` |
| 1212054 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/lazy-logs/shard-support.txt` |
| 7471230 | `🖼️figures/🏛️old-architecture/🦗️nakagin-capsule-tower.gh` |
