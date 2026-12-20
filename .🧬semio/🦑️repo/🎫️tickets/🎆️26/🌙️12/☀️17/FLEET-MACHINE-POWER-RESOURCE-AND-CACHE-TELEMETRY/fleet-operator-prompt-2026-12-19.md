# Operator Prompt for Fleet Workers (2026-12-19)

What the restricted mesh (closed verb set, no shell, no sudo) cannot do. Paste the common prompt into a Claude Code session on each worker; add the machine-specific line where one exists.

## Common prompt (every Mac worker)

```text
You run on a semio fleet worker in /Users/ueli/Documents/semio. Follow CLAUDE.md; never run git commands that modify the tree. Do these steps in order and report one line per step:
1. Run `repo fleet hostname apply` in the terminal; I type the sudo password myself. The machine must end as semio-<origin> (ComputerName, LocalHostName, HostName).
2. In 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status run `repo ./📜️script.ts status`; if it is not "running", run `repo ./📜️script.ts install` and confirm the menu bar icon shows. The LaunchAgent must contain `<key>KeepAlive</key><true/>`.
3. Check RustDesk: `/Applications/RustDesk.app/Contents/MacOS/RustDesk --get-id` must print a numeric id. If RustDesk is missing, tell me; never print or store its password.
4. Run `repo fleet why-not-ready <origin>` and fix the named blocker with repo tools only (repo cache gc, repo dependencies sync, repo fleet collect <origin>); if it needs root or hardware, stop and tell me exactly what.
```

## Machine-specific additions

| Machine | Add to the prompt |
|---|---|
| g1-m05 (Windows) | `The fleet mesh (user-level sshd on port 22977) is unreachable from g1-server (timeout to 130.75.236.11:22977). Restart the mesh service of this account, check the firewall and that the address in fleet/mesh/roster/g1-m05.json is current, then confirm with the user that g1-server's repo fleet mesh probe answers.` |
| g1-m04 (Linux) | `This worktree has a stale 💾️storage/🪶️extent/🟦️.ts (missing nativeImageBackingPhysicalBytesV1) and the store has no linux native binary. Let the replica finish (repo fleet status --origin g1-m04), then run the readiness native stage so a linux native binary is built and published.` Hostname: `repo fleet hostname apply` works on Linux as well. |
| g1-m12 | `Only ~13 GB are free and the launcher refuses with disk-unfit. Find the biggest consumers (repo fleet status --section hosts --origin g1-m12, repo cache status) and free them with repo cache gc and repo fleet collect g1-m12 --what=worktree-cache,build-outputs,repository-partitions; delete old files outside the repo only with my confirmation.` |
| g1-m09 | Never enrolled: power it on, sign in as ueli, run the fleet bootstrap of the repo, then the common prompt. |
| g1-m19 | Offline about 10 days and not in the mesh roster: power it on and check the network; lifting its retirement is your decision. |

## Outside the machines (you)

- Fritz!Box: DHCP reservations so every worker keeps a fixed IP (current addresses in `fleet/mesh/roster/<origin>.json`).
- Shelly outlets on correlation only (12) stay unverified until a plug test is run.
