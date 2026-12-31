# Review of the session relay (31 December, by reading only)

Code: `~/.local/share/semio/dashboard-former-session-2026-12-31/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/`. Nothing was compiled or run. "Read" means seen in the code. "Inferred" is marked. Not read: the pi adapter, most of the herdr protocol module, TUI label and key tables, the dashboard supervisor beyond its session calls, test fixtures.

Short names: `serve` `perm` `pres` `once` `single` `client` = `🕹️agent-runtime/🛤️relay/<folder>/🦀️.rs`; `herdr`, `launch` = `🕹️agent-runtime/🔌️adapters/🐑️herdr/…`; `hub` = `🎛️dashboard/🌀️daemon/🛰️sessions/🦀️.rs`; `view` = `🎛️dashboard/🖥️terminal/🎮️remote/🦀️.rs`; `mesh.mjs` = the live mesh sidecar.

## The ten rules

| # | Answer | Where and why |
| --- | --- | --- |
| 1 | **Partly** | Refused without permission: yes (`perm:135-138`, `serve:435-460`). Nothing in the reviewed code writes `policy.json`: yes (read only, `perm:86-91`). Refusal shows the allowing line: only in the relay's own answer (schema `Texts.not-allowed-here`). The dashboard refuses first with just "no permission" (`hub:425-426`), the gate prints no line, and the command `repo fleet agents policy allow` was not found in the live `📮️agent-mesh` (it is in the unlanded stage). A program inside a `full` session can write the file (finding 8). |
| 2 | **Partly** | Permission unreadable or malformed: refuses (`perm:76-91`). Switch unreadable: counts as off (`pres:117`). Fleet stop unreadable or stale: stopped (`perm:175-222`). "Expired" permission: not shown, a policy has no expiry. Presence and ownership records: **no**, unreadable files are silently skipped (`pres:86-90`, finding 9). Missing `host.json` skips the memory limit (`perm:160`). |
| 3 | **No** | Without a dashboard nothing shows a session: the relay only writes `visits/` and `owned/`. With one, a banner (`view:666-691`, keys `view:693-708`). Switch-off reaches running sessions only if a relay runs and its stop works (findings 2-5). |
| 4 | **No** | Ownership check: yes (`serve` `owner`, `perm:155-164`, with the hole of finding 12). No login shell for others: **no** (finding 6). No way from text to a command line: **no** (finding 7). Session ids cannot escape paths (schema pattern); the folder check is weak (finding 13). |
| 5 | **Partly** | No screen is written by the reviewed code (`once` `gather` drops `screen`; `Record` has no such field; the status record has no text). Agent task text recorded: yes (`serve:103-120`). Keys only as length: **no**, key names are recorded (`serve:115`). `herdr` appends its server output to `server.log` without limit (`launch:28,31`); whether that or its data folder holds screen text: not shown. |
| 6 | **Partly** | Unknown outcome shown and not repeated: yes (`client` `end`, `view` `disconnected` and `tick_remote`, `hub` `take`). One id at most once: **no** for `serve`, the id is only refused while pending (`serve:196`). Late execution: finding 10. |
| 7 | **No** | The limit lives in `Relay::tick` (`serve:435-460`) of the relay that holds the session. It also stops at a normal disconnect (`serve:587`), not only when the relay dies. The session server is detached and lives on. |
| 8 | **Yes, still true** | The daemon hands the token to the view (`hub:443`), which can send it straight back (`view:312-321`). The view cannot skip the step but can answer it. The schema text "the view cannot skip it" should say this. The relay, `once` and the single transport ask nothing. |
| 9 | **Partly** | Bounded: line 512 KiB, 16 in flight, 1024 queued lines, screens folded, deadlines on host calls. Not bounded: number of `serve` processes, `record.jsonl`, `inbox`/`outbox`, several in-memory channels (`serve:524`, `client:96`, `single` `open`, `hub` command channels), the stdin write in `single:35`. Cancel: none for a command; queued single calls still go out after close (`single:116`). |
| 10 | **Yes in the sources**, no at run time | No hit in relay, mesh, carrier, patch or the two dashboard files. `Needs::of` cuts the client out of the implementation name (`perm:41`), so the refusal prints `--clients=pi`. |

## Findings, most harmful first

1. **A session can start and then belong to nobody.** The host is deadline-guarded. A late `accepted` is dropped (`⏳️deadline:68-72`), the guard's `unknown_outcome` refusal releases ownership (`serve:319-325`), and the later `started` releases again (`serve:343`). The session runs, shows as foreign, has no time limit and ignores switch-off and `end`. The caller chooses `deadlineMs`, so this can be provoked. A relay death between reserve and claim ends the same way (`serve:274-288`, `started_ms` none). *Fix:* keep the reservation on an unknown outcome; adopt it by the session's label and stop it if it was not confirmed; never release while the host may still hold it.
2. **One failed first `list` switches all enforcement off.** The refusal of the internal request is ignored (`serve:319-321`), `adopted` stays false, and `tick` returns (`serve:441`). After 5 s `serve` accepts commands anyway, so later starts run without time limit, switch-off or permission withdrawal. Inferred trigger: a loaded Mac where `list` takes over 5 s. *Fix:* admit no start until adopted; retry adoption; enforce on owned records regardless.
3. **A failed stop is never retried.** `ending` keeps the session (`serve:446,457`) and only `ended` removes it (`serve:368`); the refusal of the internal `stop` is ignored. The record already says `accepted`. *Fix:* on refusal remove it from `ending`, retry with back-off, record the real result and show it to the person.
4. **Nobody watches after the relay ends.** See rule 7. `end` and `off` then depend on the dashboard's `sweep`, which needs `SEMIO_AGENT_TOOLS_DIRECTORY` (`hub:118,179-182`; nothing else in the stage sets it). Without it the host cannot open, errors are dropped, and the view still says "ending". *Smallest fix:* one detached warden per checkout (the existing `keep` process), started and seen alive **before** a `start` is admitted, that re-adopts orphans every tick and outlives `serve`; no live warden, no start. Store the tools folder in the owned record so any sweeper can end it.
5. **No notice without a dashboard** (rule 3). *Fix:* the sketch below.
6. **A terminal session is a login shell.** `{"kind":"terminal"}` without a command opens the person's shell, and with a command the shell stays (`herdr:600-610`, `launch::line` without `exec`). Admitted at `maximumMode full`, which the refusal text itself recommends. *Fix:* refuse terminal launches from remote callers until the user decides otherwise.
7. **Text reaches a shell command line.** `model` is any non-empty string (schema line 112) and is typed into an interactive shell (`herdr:616-623`). Single quotes do not stop control characters in a line editor: `"x\u0003<command>"` aborts the line and types a new one (inferred, depends on `pane.send_input` writing raw bytes). On Windows `literal` doubles only the ASCII quote, while PowerShell also closes a string on typographic quotes (`launch:46-48`). A model starting with `-` is read as an option. *Fix:* schema pattern `^[A-Za-z0-9][A-Za-z0-9._:/-]{0,127}$` for `model`; refuse control characters in every word; start the agent without a shell (argv), if the session server allows it.
8. **The permission and the switch are ordinary files of the same user.** A remote session in mode `full` can write `policy.json`, delete `off`, delete `end/` files or send `RemoteSwitch` to the dashboard daemon. "The switch wins over every permission" holds against the protocol, not against programs run inside a session. Not fully fixable for one user. *Fix:* say so in the permission text ("full means this person's account"); have the warden end everything and show a notice when the policy changes while a remote session is open.
9. **A damaged ownership record hides a running session** (`pres:86-90,175-177`): not ticked, not counted, not shown. `reserve` writes it non-atomically (`pres:185-193`). *Fix:* a file that cannot be read means stop that session id and show it; write atomically.
10. **A stale request can run much later.** The keeper executes whatever lies in `inbox/` (`once:155-165`), also after a crash or reboot, long after the caller got its answer or died. *Fix:* put an absolute expiry into `Asked` and drop expired files at start.
11. **End does not end the connection.** `end` removes sessions only (`pres:134-140`); the caller stays connected and can start a new one at once. *Fix:* `end` with no session also closes all visits and blocks that caller until the person allows it again.
12. **A start of an own session skips all checks** (`perm:155`): no mode, client, folder or count check. It reaches the host if the relay's picture is stale. *Fix:* answer `exists`.
13. **The folder that is checked is not the folder that is used** (`serve:209`, `herdr:593`): a relative path resolves against different directories, and a link can be swapped. *Fix:* require an absolute path and pass the canonical one on.
14. **The pinned key is never compared** (`perm:95-100`): `requesters` maps a name to a key, only the name is checked. *Fix:* compare with the key the transport verified.
15. **Key names are recorded** (`serve:115`, schema `Record.keys`, test line 337). *Fix:* keep `length` only, or have the rule changed.
16. **Unbounded record and processes.** A refused caller can still append up to 64 KiB task text per request (`serve` `deny`). *Fix:* no text for refused requests, rotate the record, cap open connections.

## Broken: direct and live would not work at all

- **A. Every single call is refused as invalid** (read, serde_json behaviour inferred). `redact` writes `body["launch"]["command"]` through the mutable index (`once:53`), which inserts `launch: {command: null}` into `send`, `stop`, `list` and agent `start`; the schema forbids it. A non-object line panics there. *Fix:* `body.get_mut("launch").and_then(|l| l.get_mut("command"))`.
- **B. Live sends no user name.** The gate wants `sessions <user>`; the carrier sends `sessions` (`🛰️mesh/🦀️.rs:31-32`), so the answer is `argument-invalid`.
- **C. Live has no client program that can stream.** `mesh.mjs call` collects the whole output and prints the last line when the call ends, with no input for this verb (`mesh.mjs:507-523`). The patch does not change it, and `hub` sets `mesh: None` (`hub:118`). *Fix:* a mesh client subcommand that wires stdin and stdout through ssh, with the same roster and host-key checks.
- The gate's refusal of `sessions` prints JSON where the client waits for a greeting, so the person reads "foreign or older relay protocol".

## Compile errors

None seen in the files read. This says little: no type check ran, and workspace lints, `machine_state` callers, TUI labels and the Rust gate fixtures were only spot-checked or not at all.

## Sketch: a notice without a dashboard (rule 3)

One program, the warden of finding 4, also shows the notice. No new library, only what the system ships.

- A new relay mode `warden`, detached, one per checkout, writes `relay/notice.json` `{pid, atMs, shown}` every second. `admit` refuses `start` (new verdict `no-notice`) unless it is fresh and `shown`. If the notice program fails or closes by itself, the warden ends all remote sessions.
- The window names caller, user, session and time, with the buttons "End sessions" and "Switch remote control off", English and German. Caller and user are passed as arguments, never built into a script. Closing it without a choice opens it again.
- macOS: `/usr/bin/osascript` `display dialog` with `on run argv`; only when `launchctl managername` says `Aqua` (ssh may start outside it: must be measured).
- Linux: `zenity` or `kdialog`, only with `DISPLAY` or `WAYLAND_DISPLAY` of the person's session; neither present: refuse. A passing `notify-send` is not enough.
- Windows: `powershell.exe` with a Windows Forms window in the signed-in session; a service in session 0 cannot show it: refuse.
- `shown` means the program is still running after a short wait. It does not prove that a person looks (locked screen, other user). Say so.

## Before direct or live is switched on

Direct: findings 1-7, 9, 10 and A. Live: the same plus B and C. The person must be told finding 8 before allowing `full`.
