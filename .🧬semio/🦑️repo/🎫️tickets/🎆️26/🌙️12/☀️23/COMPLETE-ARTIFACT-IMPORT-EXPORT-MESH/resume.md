# Resuming after the usage limit (2026-12-23)

Agents stopped with HTTP 429 (usage limit) from about 21:40. The weekly window resets at 22:00 local time. Each keeps its history: continue it with SendMessage to its id, do not start a new one.

Order: first the ones others wait for, then the rest in batches, checking that a batch is accepted before the next.

1. runtime a6ba966fa0c2f13f4, hubs-geometry a393322d5499bb722, hubs-text ab2f803407442c340, hubs-media a89511fcc451ffea9, formats ac4eb58efc05e7238, layout aaafc765e2d5a507c
2. cad abedde618942ff44d, puzzle af9977130ea416d74, block a76c8db88c0e26784, lowpoly a427b9c1cd90192dd, remodel a8fac51bbc67a5e52, bim a3aa198e72ee01e6e, process aa18181dc36ab6f7e, raster a0a0b6f3a0a809bd6, draw a4aa33581a536481d
3. procedural ac6d81d709f2eab9e, fem a1327af873788498b, gis aabefabd65892c5c1, wfc a4f3bd4268591678b, note-writer a78bc87a832bf8e27, norm a8ae92c9e210014e0, energy a70cf11d4635c331a, architect a1c9800dd23a423df, logic a6f4915ef088f4189, graphs a5e15d8489c8087c7, timeline a36c5b70fce831aeb, media-misc ab733a360dc24411b, codecs a87589f78c419056f, matrix a8c3dbb49f5799992

Skip any that is still running or has finished. A stopped agent may have left a file half edited: it first makes its own folders compile.

The runtime agent must also accept the composed carrier when it opens an imported payload (contract.md, "Composed artifacts"). Tell every agent resumed here to re-read contract.md.

## Waves (replaces the batches above; at most about 8 agents at once)

- Wave 1, running since 22:04: runtime, hubs-geometry, hubs-text, hubs-media, formats, cad, layout.
- Wave 2, each started when a wave 1 agent finishes: puzzle, draw, raster, remodel, lowpoly, then matrix.
- Wave 3: block, bim, process, gis, graphs, note-writer, timeline.
- Wave 4: fem, wfc, procedural, norm, energy, architect, logic, media-misc, codecs.

Check get_usage before each start. Continue agents through SendMessage; tell each to read "Pace" in contract.md.
