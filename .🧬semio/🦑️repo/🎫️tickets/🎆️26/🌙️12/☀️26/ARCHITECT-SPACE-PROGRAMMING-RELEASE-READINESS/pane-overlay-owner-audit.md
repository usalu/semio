# Pane overlay owner

Renderer receipt 20261228T092305207Z-6981-kxbov5 fails collection on NodeGraph/🖼️dag-overlays/🟦️.tsx:9 importing PaneOverlay from elements/📍️PaneOverlay/🟦️.tsx. The owner was absent live at inspection and absent from the accessible retained source cuts. A bounded framework TS/TSX scan found no other definition of PaneOverlay.

NodeGraph uses anchored placement above, below, center and above-start, width and wrap. TiledMapHost/🟦️.tsx:11,105 separately needs the same PaneOverlay with a forwarded ref, passive mode, width and class; TiledMapHost/🎞️map-render-effects/🟦️.ts:2,337 also imports placePaneOverlay for imperative positioning. The evidence does not establish a safe canonical import redirect or the complete positioning contract. No runtime source, stub or test was changed.
