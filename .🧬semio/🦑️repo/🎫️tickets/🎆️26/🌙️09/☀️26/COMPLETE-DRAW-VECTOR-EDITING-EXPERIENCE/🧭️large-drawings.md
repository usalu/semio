# 🧭️ Large drawings (a063, 28 December; read from the live tree, nothing run)

## The shown limits

1,024 layers and 65,536 authored path segments, set by draw itself (`🧬️schema/🚧️limits/🦀️.rs`); the scene preparation and
paint jobs are built to these numbers (1,024-bit reuse set, entry indices below 1,024, hard caps of 65,536). No such limit was
found in the canvas host, wgpu or the wire (not searched exhaustively). Editing refuses to grow a drawing past them, so the
whole-picture message is reachable only by two writers at once, a loaded file or an older one.

## Draw what fits (next, not written)

One function in `🧵️mounted/🚧️excess` returns the longest prefix of top-level layers within both numbers and how many it left
out. Both consumers must take the same prefix: the preparation (`🧵️mounted`, which today returns early) and the canvas render
of editor and viewer (which today returns the message scene in place of the picture). The sentence then goes over the picture.
Law: a document of 1,100 layers shows 1,024 and says that 76 are not shown; a click takes a shown layer.

## Chunks per layer (later)

Each chunk would be its own prepared scene within today's numbers, the canvas would join their records and picking would ask
each in turn. The hard part is whatever crosses chunks: clipping masks, booleans and text on a path must be resolved before the
split.

## Hit geometry: centre lines

Lists `full-cache-keeps-the-picture`, `thick-line-module`, `centre-line-{data,point,frame,lasso,placement,switch}`. A stroke
is held as one point per flattened vertex; placement still asks for outlines. Open after them: a TypeScript twin of
`〰️thick-line`, and a law for a centre line under a rotated or unequally scaled object.

## Lasso over an even-odd shape with a stroke

By reading, a person notices nothing: the interior check of a centre-line stroke looks at the fill alone, but a lasso side that
reaches any stroke paint has already refused the object; the only difference is that a side lying exactly on the stroke's edge
now counts as cutting it.
