# Managed Norm Snapshot Alignment

`align-norm-snapshot.ts` uses the official staged settler to retain nine explicitly pinned parent files, while preserving caller-hashed authored files from the live tree. It holds the managed parent and new snapshot for the specified live owner, verifies the parent ledger and physical bytes, confirms the two current release attestations against the parent, and checks the five release source rosters against the aligned ledger. The older Energy, Materials and Structural attestations supply paths only; their recorded hashes are not treated as parent hashes. The output names every retained path and marks Base for rebuild and all five components for final receipt checks. A changed receipt, source byte, unexpected roster difference, unsafe path, executable file or cancelled operation refuses the capture. The custom settler does not run the default Cargo-lock reconciler.

The seven DIN files matched the following hashes when checked. Use a genuinely long-lived owner and add further `path=sha256` arguments for any additional confirmed Base-only fix after its bytes are final:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
D='✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any'
OWNER=<live-owner-pid>
repo "$T/align-norm-snapshot.ts" --hold-for "$OWNER" /Users/ueli/.lv/o/3f08/c/181f4fa150a9 \
  "$D/🖐️handcrafted/🦀️.rs=a793a0a6c45d64123d3690acd31d70ac33859f5f62852d1f8e2152977d91d3b8" \
  "$D/🖐️handcrafted/🪟️windows/🏠️room-table/🦀️.rs=b6dd286de87465c04e0943d769b6a8c44438c7ae2f64867e9120c5a86a2b8ccf" \
  "$D/🖐️handcrafted/🪟️windows/🌡️comfort-chart/🦀️.rs=eb06799d0fb7fc8fffe0e4d1de67b5187d938355649371cf01ad0e48109dceef" \
  "$D/🖐️handcrafted/🪟️windows/🌬️ventilation/🦀️.rs=c40bc9860fd055db6d368b3dda5fdb11f52675d1306709c16fb67fb6377995aa" \
  "$D/✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs=2da1589623d8dcfbd61e476bd1df7be87953f8571f5b03fc1ac35b5b5095fe0d" \
  "$D/✏️editor/🧪️tests/🖐️handcrafted/🔣️.json=7cc3325be5e6893733979aed99691770e56ec3a0731bf60df4011d7c539b04d6" \
  "$D/✏️editor/🧪️tests/🖐️handcrafted/🟦️.test.ts=f869f0e7ac4e2be7dd93d69be35616398c7bfc24579dbe43f53cb1390eab541a" \
  > "$T/🗑️generated/norm-aligned-snapshot.json"
```

The isolated suite passed 11 tests and 24 assertions, including a real small managed capture and independent digest comparison. All nine pins matched both the held parent ledger and its physical bytes. No full capture or build was started by the helper's author. The coordinator's later attempted invocation was cancelled during parent verification, before staging. An aligned snapshot does not make old receipts current: rebuild Base and run the official final receipt checks for every component after publication.
