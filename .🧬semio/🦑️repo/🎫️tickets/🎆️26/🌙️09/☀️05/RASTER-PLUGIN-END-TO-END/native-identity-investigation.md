# Raster Native Identity Investigation

The long differential run `20261211T021717848Z-19460-odmgfn` passed 93 of 94 executions; only the Rust identity carrier law failed. It reported 687 printed bytes against 672 fixture bytes, first differing at byte 100. That offset is immediately after the opening brace of the first layer in the committed demo carrier.

The native record printer emits spaces inside lists of records and ranks scalar fields ahead of block and list fields. The committed example instead begins `{ordinal` and places `transform` before `width`, `height`, and `image`; it is therefore not the current canonical spelling. The test correctly checks byte equality and should remain strict. Parsing and re-parsing already pass the semantic law before the byte assertion.

The report does not include printed bytes. The build host was retired by automatic cleanup, so the complete 687-byte output has not been independently recovered The predicted fixture update below was subsequently verified against the real codec. The full official differential remains to be rerun.

## Independent Prediction Check

`native-identity-prediction.py` constructed a 687-byte predicted carrier in the generated area and compared Python-tokenized fields globally and separately within each layer, retaining both transform blocks. These structural checks pass; they do not prove full semantic equivalence or canonical output.

The existing Python `identity_handler` reads only the separate derived JSON snapshot and explicitly delegates the DSL carrier laws to Rust. It has no DSL byte input or DSL parsing API, so passing it the predicted carrier would not test that carrier. The original fixture was retained under generated before the predicted update; actual codec verification is recorded below.

## Retained Executable Search

The official subject lane `p98515` was retired. The case cache is empty and its work directory retains only the test plan and markers. Published Cargo artifact receipts contain no Raster or test-host executable, and the ticket has no preserved native-host replay. `repo semio --help` attempted a Cargo run rather than invoking an already-built standalone codec, so it was cancelled. No proven callable binary was found.

## Fixture Update Before Real Codec

The live 672-byte fixture and the official source-cut input had the same SHA-256 `a979a38c54010eb9b91317b45839124ebb37be53900af24204dc70e1ca2f4123`. Its bytes were saved in the generated probe directory before applying the 687-byte predicted spelling. The new fixture hashes to `11d78fcb34b6d52af8804312edc81478d466de64e12b6e3942364d5e91c7b192`. This was a reversible predicted formatting correction; the subsequent real-codec result is recorded below.

## Official Case Input Comparison

The recorded subject plan lists 43 declared fixture inputs with truncated SHA-256 digests. Comparing these against the live tree found 42 unchanged, none missing, and only the demo DSL fixture changed (`a979a38c54010eb9b91317b45839124e` to `11d78fcb34b6d52af8804312edc81478`). The feature and both adapters remain byte-identical to source cut `repo-3`, whose receipt digest matches the official run source digest `sha256:8aec4e687811f17765bf130d1dd814abc2f0fb9842f901591e4c3cc8dafee2d6`. The broader 986-file manifest was not located, so this comparison does not cover every compiled source.

## Real Codec Verification

Governed probe run `20261211T025535266Z-34806-k4qgal` completed successfully. The actual Rust codec printed the saved original as exactly the 687-byte updated fixture. On the updated fixture, printing again reproduced the same bytes. Independently parsing both JSON replies with Python confirmed the original and updated decoded snapshots were equal, and each decoded snapshot equaled its own reparsed snapshot. This directly verifies carrier identity and semantic preservation for this fixture; the broader official case was not rerun.
