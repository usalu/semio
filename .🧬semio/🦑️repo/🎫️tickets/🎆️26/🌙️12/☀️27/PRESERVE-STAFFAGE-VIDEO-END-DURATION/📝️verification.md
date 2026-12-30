# Staffage browser video duration

The two-placement export audit reproduced a one-second MP4 that WebKit decoded at 0.543 seconds. At 4 fps, a two-second recording decoded at 1.844 seconds. PNG sequences in the same trials contained the expected timed samples. WebKit decoded the corresponding WebM files at about one and two seconds.

MP4 recording now includes a terminal sample after the last scheduled picture's display interval. The browser recorder measures its pacing from the first painted frame. The WebM recorder keeps its browser-provided final frame duration. Both recording paths clean up canvas tracks after completion, cancellation or failure and use a timed canvas stream when manual frame requests are unavailable.

The isolated oracle bundles the actual TypeScript ports, captures in Chromium and decodes the resulting bytes in WebKit. It checks dimensions and a 150 ms timing tolerance for MediaRecorder scheduling.

| Format | Pictures | Frame rate | Scheduled | Decoded |
| --- | ---: | ---: | ---: | ---: |
| MP4 | 1 | 2 | 0.500 s | 0.551 s |
| MP4 | 2 | 2 | 1.000 s | 1.068 s |
| MP4 | 8 | 4 | 2.000 s | 2.102 s |
| WebM, browser | 2 | 2 | 1.000 s | 1.002 s |
| WebM, library | 2 | 2 | 1.000 s | 1.000 s |

The independent composed-scene rerun used two different assets. WebKit decoded the Chromium MP4 exports at 1.069 s and 2.101 s for one- and two-second intervals, and WebM at 1.006 s and 2.004 s. Both videos changed frames, both PNG ZIPs contained the expected independently decoded frames, and the quick SVG contained both asset groups. The encoded timestamp of each individual video frame was outside the decoder probe’s coverage.
