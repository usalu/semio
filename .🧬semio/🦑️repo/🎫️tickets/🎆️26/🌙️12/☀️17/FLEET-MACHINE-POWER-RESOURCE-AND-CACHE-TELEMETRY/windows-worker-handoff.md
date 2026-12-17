# Windows Worker: Machines and Storage Tabs Acceptance

Run this on g1-m05 (Windows, `C:\semio`). Read `AGENTS.md` first. Work in this ticket and in `26/11/22/PREVENT-BACKGROUND-SYNC-TERMINAL-POPUPS`. Create no branch, worktree or commit. Re-read shared files before editing them.

The Windows tray client in `🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\👷️worker-status\🪟️windows\` has gained `Machines.cs` and `Storage.cs`: a Machines tab, a Storage tab with a plugin table and scoped clearing, a tray line showing this machine's watts, CPU and memory, and `--verify-machines <worktree>`. It compiles with 0 errors in a net48 check build on macOS (`csharp-check/check.sh`), but it has never been built with `csc.exe` or run on Windows.

1. Run `Install.ps1 -Worktree C:\semio -VerifyOnly`. It must compile with `csc.exe` and pass `--self-test`.
2. Run `SemioWorkerStatus.exe --verify-machines C:\semio`. Expect `machines=21` or more, a positive outlet count and `partial=False`, read from the mounted store through `🟨️machines.mjs`.
3. Run `Install.ps1 -Worktree C:\semio`, then check in the tray:
   - The menu line shows g1-m05's watts. Its Shelly plug is `shellyplugmg3-083af2d66420`.
   - The Machines tab lists every machine and the outlets no machine claims.
   - The Storage tab shows the categories, the targets and the plugin table.
   - Preview works for `run-logs` and for one plugin. Clear only `run-logs`.
   - Cancel stops a running clear.
   - No window takes focus unless asked.
   - No console window appears. Watch with the foreground trace from the 26/11/22 ticket.
4. Write `windows-worker-status-<date>.md` in this ticket: commands, outputs, screenshots described in words, and everything unverified. Fix any Windows-only fault in `🪟️windows\*.cs` minimally, then re-run `csharp-check/check.sh` or `Install.ps1`.
