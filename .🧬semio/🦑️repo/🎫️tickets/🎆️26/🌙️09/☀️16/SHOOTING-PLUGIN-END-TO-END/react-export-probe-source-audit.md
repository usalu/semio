# React export probe source audit

No concrete mismatch was established by this read-only source audit. The browser has not yet been observed ready, so this does not establish that the probe passes.

- `browser-export-probe.mjs:59–64` expects JSON in `shooting.shooting.ops`; `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️document/🦀️.rs:88–92` emits that filename and JSON.
- The probe's `PNG Rectangle` tree action at `browser-export-probe.mjs:86–89` is authored as a catalogue tree item targeting `addShot` in `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️catalogue/🦀️.rs:39–55`. The handler creates the shot and its saved camera in `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📷️shot/🦀️.rs:237–245`.
- The Save and export labels at `browser-export-probe.mjs:61,116,180` match the shell command declarations in `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs:86–89`. The inspector uses labeled select and input controls for the probed settings in `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:65–104,126–165`.
