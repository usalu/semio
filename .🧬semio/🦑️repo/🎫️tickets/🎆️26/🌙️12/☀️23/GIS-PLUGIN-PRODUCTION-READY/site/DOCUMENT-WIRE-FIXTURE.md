# Document wire fixture investigation

The document-pack-wire-adapter test imports `../../🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/📥️media-refusal.json`. Resolving from its test directory reaches the PluginRuntime fixture directory, which exists. The sibling `🔒️channel-close.json` imported with the same relative prefix exists there. A filename scan across the framework found no media-refusal fixture; a broader workspace filename scan found no JSON fixture with that name. Thus there is no evidence of a stale relative path to an identical fixture.

The refusal test requires an `instance` number and a structured `fault` encodable by `encodePackValue`. It synthesizes an Error frame correlated to the submitted sequence and asserts that `importAppMedia` rejects with `SemioFaultError` whose `fault` matches the fixture. The intended specific fault payload cannot be inferred from those assertions.

No test or fixture was changed. The bounded next action is for the fixture owner to restore the authoritative language-agnostic refusal case and its intended fault payload, then run the owning test through `repo test-file`. Do not replace it with an invented payload or remove the test merely to admit the graph.

## Resolution

The parent worker authored the missing fixture from the existing typed Fault contract and ran the actual adapter test successfully.
