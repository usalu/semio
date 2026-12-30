# Stock Firefox synthetic DOM-drop smoke

`firefox-bidi-drop.ts` and `run-firefox-bidi-drop.py` add a separate smoke without changing the existing native-picker test. The probe verifies the canonical Forest GLB's 86,112 bytes and SHA-256 in the runner and in the page, transfers its exact base64 through a BiDi function argument, constructs a `File` and `DataTransfer`, and dispatches a bubbling drop to a visible identified app window. It requires the asset name, a changed decoded preview, and nonempty changed geometry from the app's SVG exports. It captures exported Blob contents only during the two export operations.

This is a synthetic DOM-drop app compatibility test. It does not exercise an operating-system drag, a trusted drag event, or the native picker.

The TypeScript transpiler parsed the probe. A mocked page exercised the actual BiDi function declaration, file name, event, transfer, byte count and hash; Python independently verified the fixture hash and parsed the wrapper. A mocked browser launch exercised the wrapper and its real loopback server. These checks do not establish Firefox application compatibility.

The browser was not started: the capacity sample showed 47 MiB of admitted headroom, six running grants and eight waiting requests while the final native link was pending. When capacity is available, run one browser at a time against the intended package:

```sh
repo --language=en capacity run --memory=2048 -- repo tools exec --light python3 -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/run-firefox-bidi-drop.py' '<package-directory>'
```

The wrapper accepts the existing runner's `--entry` and `--asset-fallback` options. A real run must pass before this smoke can be reported as Firefox compatibility evidence.

## Live result

The installed package passed the stock Firefox probe (20261229T142005882Z-67682-n52npi) under the 1,150 MB and three-core grant. The browser received all 86,112 Forest bytes with the pinned SHA-256, targeted `shooting-scene`, registered the asset, decoded a changed drawing, and exported SVG with changed geometry and no JavaScript errors. This exercises the installed app’s DOM-drop pipeline. The OS picker and trusted desktop drag remain outside this test.


## Installed release and native chooser follow-up

The refreshed Pages bytes passed the same app-level Firefox DOM-drop smoke as part of the complete staged acceptance (20261229T145208133Z-61908-qmt5pn). The exact same receipt was later installed and checked independently.

On the physically installed release, a separate headed stock Firefox BiDi automation run reported `picker-cancel` before `picker-change`, even though the delayed change contained the exact 86,112-byte Forest file. It produced no file read, asset or changed drawing, and logged no JavaScript error (20261229T150713287Z-97248-pi7z2t). This ordering is consistent with the earlier standalone Firefox cancellation and does not establish a defect in the user-driven chooser. The optional headed native test uses the real local chooser for file selection, skips the BiDi picker event subscription and never invokes `input.setFiles`. It keeps the file read, asset and changed preview assertions.

The two Firefox harness modes passed five focused tests (20261229T151313826Z-19094-951mle). A real headed attempt reached the native selection step on the installed site (20261229T150951870Z-3349-9h8etx). Desktop accessibility timed out twice, and the isolated browser was stopped without a selection. The temporary profile was verified unlocked and removed.
