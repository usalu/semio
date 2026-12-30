# Three finds left as they are, for their authors (a45311, 22.12)

## Red squirrel catalogue
`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals/red-squirrel/🔣️.json`: `/asset/representations/200` and `/500` are `unavailable` in the tree, authored at HEAD. Please say which is meant.

## Draw viewer canvas
Tests `include_str!` the fixtures `raster-framing.json` and `raster-admission.json`, which were never committed. The test target cannot compile until they exist. Please add them.

## wgpu keyboard
The focus handling from `1495e8afd44` calls `acknowledge_focus` and names `TreeWindowFocusRequested`; neither is defined anywhere. Please define them or take the call out.
