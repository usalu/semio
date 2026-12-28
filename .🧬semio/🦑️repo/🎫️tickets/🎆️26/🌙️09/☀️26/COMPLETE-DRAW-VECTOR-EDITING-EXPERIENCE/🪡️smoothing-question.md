# 🪡️ Smoothing: host or core? (27 December, by reading; nothing ported)

## What preview e11 does (host)

`📐️Canvas2dHost/🪡️freehand-smoothing` (82 lines) + `🗂️layers-session`: pencil and brush samples are averaged where the hand trembles (steps of at most 4 px), points within 0.8 px of the line are dropped, no stretch is longer than 32 px, corners turning more than 60° are kept; the program receives only the thinned points.

## Recommendation: not in the host; in draw's core

- A line smoothed in the host depends on the host: the wgpu shell, an agent or a test sending the same samples writes a different path.
- The core already owns the stroke: `〰️fitting` `StrokeFitter` (`push` drops samples closer than a quarter of the tolerance; tolerance = pick pixels / zoom).
- The host's reason was memory per cubic on the preview core. The third core changes that cost; measure it (`🧪️load-bench/pencil.sh`) before smoothing anywhere.
- The tight spirals that came out angular (a305) are a fault of the host's thinning; do not port it.

## Question to decide

Measure the third core first, or smooth in the core now? If now, the list is:

1. Law first: a trembling straight stroke fits one curve; a corner stays a corner; a tight spiral (radius 10 px, five turns) stays within tolerance of its samples; samples in one batch or one by one give the same path.
2. Average jitter in `StrokeFitter::push` (window of three, only for steps of the tolerance's own scale, never across a corner).
3. No separate thinning: the fit already bounds the error; raise the tolerance only if the measured cubic count asks for it.
