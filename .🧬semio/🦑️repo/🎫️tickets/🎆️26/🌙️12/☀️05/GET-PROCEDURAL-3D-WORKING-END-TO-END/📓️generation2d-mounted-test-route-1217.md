# Generation2D Mounted Test Route

The independent workspace `✏️s/🧑‍💻dev/🧩️composition` has one member, its own `Cargo.lock`, and package `semio-s-composition-laws`. Its `generation2d-mounted-svg` target executes `committed_demo_history_exports_current_svg_bytes`: it registers the real Draw extension, drives the editor's settled preview, submits `drawing:svg` through host media publication and checks the segmented output after initial, Apply, Undo and Redo. It checks the export command declaration but does not execute the shell command. The `generation2d-mounted-text` target executes `authored_text_graph_reaches_registered_preview_canvas`: it loads an authored graph, routes real Draw `readText` replies and verifies their binding, content, font and transform in the registered preview canvas. It is not a browser paint test.

The smallest isolated Cargo selections, subject to the gate and available capacity, are:

```sh
repo cargo --store=isolated --configuration=prototype -- test --manifest-path '✏️s/🧑‍💻dev/🧩️composition/Cargo.toml' -p semio-s-composition-laws --test generation2d-mounted-svg committed_demo_history_exports_current_svg_bytes -- --exact
repo cargo --store=isolated --configuration=prototype -- test --manifest-path '✏️s/🧑‍💻dev/🧩️composition/Cargo.toml' -p semio-s-composition-laws --test generation2d-mounted-text authored_text_graph_reaches_registered_preview_canvas -- --exact
```

The composition package declares many common dev-dependencies including Generation3D crates, so selecting one target does not establish that it avoids a native target cap, missing compiler receipt or cold dependency build. No Cargo build or test was started during this inspection. The source cut `6093cd9457d1` was not independently inspected.
