# Browser source capture progress

The explicit release capture can continue settling Cargo locks after its file-copy progress reaches the last chunk. Its checkout API already emits lock settlement events. The browser-site caller now forwards both those events and file-copy progress to stderr, preserving its JSON digest on stdout.

The owner law reproduced the missing event port in run `20261229T171958791Z-2867-ou8stl`. After the repair, two capture owner tests passed with 22 assertions in `20261229T172012653Z-6704-tci05o`. The prior source capture `20261229T165726524Z-17263-qame7c` had already copied its product sources when the later native compile exposed three mutation errors. It was cancelled with exit 130 while settling dependency locks because that source could not produce the release. The fresh source capture is `20261229T171729643Z-69300-qxqcbe`.
