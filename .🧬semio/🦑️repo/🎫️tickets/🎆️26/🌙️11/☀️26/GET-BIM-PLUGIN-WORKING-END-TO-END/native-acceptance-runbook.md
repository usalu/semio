# 🧭 Native BIM Acceptance Runbook

Ticket: `GET-BIM-PLUGIN-WORKING-END-TO-END` (2026/11/26). Log: `🗑️generated/dec4-native-desktop.log`.
Launch: `SEMIO_DEFAULT_EXAMPLE=house SEMIO_RUNTIME_DIAGNOSTICS=1 SEMIO_LOCKED_LOCALE=en`.

Set once:

```sh
TICKET='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END'
LOG="$TICKET/🗑️generated/dec4-native-desktop.log"
CENSUS="$TICKET/native-family-census.py"
export SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache
```

## Status at preparation (2026-12-05 18:51 PST)

- The log has 2148 lines and zero `[TRACE]` lines. It is still in the repo build phase (graph slice). No House selection, world3d surface, ui-doc ingress or ui-scene-resource evidence exists yet, so no step below can pass today.
- The fixture self-test passes: `native-scene-events-check.py` prints `scene events: direct and CLI cases pass`.

## 1. Grep patterns and byte intervals

All offsets are zero-based, line-aligned byte offsets from `grep -b` (start of the matching line). The census uses an exclusive end, and the byte before `end` must be `\n`.

| Item | Pattern (fixed string unless noted) |
|---|---|
| House selection | `[TRACE] wgpu-shell session example {"exampleId":"house"` |
| World3D surface id(s) | regex `world3d surface=[^ ]*` (extract the id after `=`) |
| Window ingress (id + generation) | regex `ui-doc ingress window=[^ ]+ generation=[0-9]+` |
| Resource events | `[TRACE] ui-scene-resource ` |
| Faults (census refuses) | regex `ui-doc (resource\|reconcile\|page) fault\|panicked at` |

Commands:

```sh
grep -n -F '[TRACE] wgpu-shell session example' "$LOG"
grep -o 'world3d surface=[^ ]*' "$LOG" | sort | uniq -c          # must be one id for this run
grep -b -E 'ui-doc ingress window=[^ ]+ generation=[0-9]+' "$LOG" # offset:line; 1st = initial, 2nd = reopened
grep -b -F -m1 '[TRACE] wgpu-shell session example ' "$LOG"       # SESSION_OFF (House selection line start)
```

Intervals:

- Initial window: start = `SESSION_OFF`, end = the byte offset of the reopened ingress line (the second ingress match). If no reopen yet, end = last complete line end (`wc -c` size, minus a trailing partial line if the last byte is not `\n`).
- Reopened window: start = `SESSION_OFF` (the census needs the House selection inside the interval to set `houseSelected`), end = last complete line end. The census ignores draws before the reopened ingress generation, so old draws cannot leak in.

## 2. Census commands

Initial window (generation `G1`, window `W1`, surface `S`):

```sh
cd /Users/ueli/Documents/semio && repo tools exec --light python -- "$CENSUS" "$LOG" \
  --surface '<S>' --window '<W1>' --generation <G1> \
  --start-byte <SESSION_OFF> --end-byte <END1>
```

Reopened window (generation `G2`, window `W2`, same or different surface `S`):

```sh
cd /Users/ueli/Documents/semio && repo tools exec --light python -- "$CENSUS" "$LOG" \
  --surface '<S>' --window '<W2>' --generation <G2> \
  --start-byte <SESSION_OFF> --end-byte <END2>
```

Interpretation (JSON on stdout, exit code 0 or 1; exit 2 means usage or byte-boundary error, see stderr):

- `houseSelected`: must be `true`.
- `censusPass` (must be `true`): `houseSelected`, zero `faultCount`, and two consecutive stable draw censuses (`qualifiedCensusCount` at least 2, `lastCensus` set).
- `pageDrainPass` (must be `true`): at least one verified lane for the window and generation, zero `errors`, zero `pendingRequests`, all lanes verified.
- `nativeEndToEndPass`: always `false` by design. It is not a pass criterion. Presentation, screenshot and close ownership are verified by the manual steps below, not by the census.
- Accept an interval only when `censusPass` and `pageDrainPass` are both `true` and exit code is 0.

Manual checks still required: the visible Family House geometry (screenshot saved under `🗑️generated`), the World window dismissal, and the reopened window showing the same model.

## 3. Close and reopen the World/3D window

No IPC or command route was found in the ticket docs (`native-family-smoke.md`, "Native close and reopen interaction"). The only documented route is keyboard:

1. Focus the World window. Close it with its dock-tab close chip or `Cmd+Shift+W` (Mod on macOS). Observe the window disappear from the dock before continuing.
2. Record the offset after the close: run `grep -b -E 'ui-doc ingress' "$LOG" | tail -1` and the `wc -c` size, so the old interval has a clean boundary.
3. Open the shell search palette with `Cmd+P`. Search `World` (Viewer label, kind `bim-view-world`). The Editor variant is `3D` (`bim-edit-world`). Select the result in the Windows group.
4. Wait for the new `ui-doc ingress window=... generation=...` line (second ingress match) and for the reopened pages and draws.

Not verified: whether a native IPC or CLI route exists. Do not assume one; the palette route is the only documented one. Plan (`bim-view-plan` / `bim-edit-plan`) is not part of this runbook.

## 4. Automated extraction

Run after the close-and-reopen cycle has completed (or after the initial window has produced its census):

```sh
sh "$TICKET/native-acceptance-extract.sh" "$LOG"
```

The script is read-only: it writes only to stdout, never modifies the log, and calls the census through `repo tools exec --light python`. It prints the selection line, surface ids, ingress lines, fault count, the byte intervals and both census results. Exit 0 means both intervals passed `censusPass` and `pageDrainPass`. Exit 1 means a pass criterion failed or evidence is missing. Exit 3 means the reopened window has not been observed yet.

Note: the census reads only complete lines. Do not run it while the log tail is mid-write without the script's end-of-line rounding.

## 5. Self-test (run before acceptance)

```sh
cd /Users/ueli/Documents/semio && SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache \
  repo tools exec --light python -- "$TICKET/native-scene-events-check.py"
```

Expected output: `scene events: direct and CLI cases pass`.
