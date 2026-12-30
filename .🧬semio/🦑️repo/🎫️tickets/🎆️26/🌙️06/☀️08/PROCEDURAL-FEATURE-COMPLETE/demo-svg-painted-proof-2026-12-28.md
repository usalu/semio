# Demo SVG painted-outline proof

The existing SVG checker validates XML, the viewport, and the expected path geometry, but accepts that path with either stroke=none or display=none. A direct current-source check demonstrated both false positives (run 20261228T150615115Z-72511-dyzkg6). This is an acceptance gap; it does not establish that the current producer emits an invisible drawing.

The ticket-only verifier first runs the existing geometry checker, then uses the installed sharp/librsvg renderer to sample transparent interior and four dark outline points for this specific Demo rectangle. Both ticket browser drivers now await it. This is a bounded visual witness, not a general SVG rendering policy or proof of every pixel. The synthetic neutral cases follow the current SVG writer structure: svg viewport, translated group, and path with explicit fill, stroke and stroke width. Actual native-exported bytes have not yet been checked by this new witness.

Run the fixture from the repository root:

```sh
repo tools exec --light bun -- test ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/demo-svg-visibility.test.ts
```

The test covers initial width 30 and edited width 34, and rejects absent stroke, display suppression, zero opacity, off-page translation, and solid fill. The red test before the raster witness failed as expected (20261228T150746141Z-77794-oyu5o4); the completed fixture passed seven assertions (20261228T150920189Z-88356-owgvxm). Both changed drivers passed Bun syntax checks (20261228T150920184Z-88355-4zkukm and 20261228T150920186Z-88357-lqiytu). The oracle uses the already installed sharp 0.34.5 and librsvg 2.61.2; it introduces no product dependency. No browser, native compilation, or actual export was run.

Current source declares Export Drawing with SVG as its default format and a mod+shift+e shortcut in the Generation2d editor standard. The export request resolves the selected format and downloads the retained evaluation output. The SVG writer emits an svg root, a translated group, and path paint attributes. The historical baseline evidence belongs to an older package: the shortcut probe waited for a form before subscribing to the download, and the separate menu probe stopped at its staged form. Neither demonstrates a current writer defect.
