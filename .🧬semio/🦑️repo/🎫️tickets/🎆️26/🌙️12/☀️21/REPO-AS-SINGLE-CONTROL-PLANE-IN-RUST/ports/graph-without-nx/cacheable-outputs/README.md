# 🚧️ A target whose product is files replays only with declared outputs

`cacheable-outputs.patch`: apply on live with `patch -p1`. Independent of `../crate-split/assemble-repair-on-split.patch`; either order applies. `11a-producer-half` is already on live.

- Cause: `admitted_outputs` of the Rust producer exempted every target with `execution.kind == "native"`, so the derived `build` of every crate was cacheable without outputs. TypeScript and the Python oracle withdraw it.
- Also: a `null` `rustBuildIntent` now counts as declared, as the shared case says.
- A stored Wasm package keeps its claim: its receipt output is added after inference, TypeScript adds it before admission.
- Cases: two rows in `📥️inference/🎯️target-policy/🧪️tests/🔣️.json` (`outputs`); the Rust producer now runs those rows too.
- Run so far: the 15 rows against TypeScript and Python (0 differ). Rust not compiled, not tested.

## Left different (the producer replays less than TypeScript)

- TypeScript artifact `build` targets: the producer withdraws the claim before the receipt output is added.
- Command targets whose key needs a command closure the producer does not compute (deliberate).

Found by reading both producers, not by comparing two sealed graphs.
