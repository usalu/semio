# Draw keyboard nudge releases and preview recovery

The 2D session now tracks the direction keys that actually contributed to a keyboard nudge. Releasing one direction no longer commits while another is still held. When the last key is released, the existing 400 ms grouping window applies. If a browser never delivers the release, a 2.2-second inactivity timer settles the edit after the last accepted key press and clears the preview. Key repeats refresh that timer. A late release cannot send a second edit.

The language-neutral vectors reproduced both failures before the fix in `20270101T134716697Z-47458-khl71h`. After the fix, 28 canvas tests passed in `20270101T134744213Z-53458-h9wx2t`. The new vectors also check displacement against Canvas DOMMatrix. The exact changed-file diff check passed in `20270101T134906020Z-70859-jii1wl`.

Chromium and WebKit passed the mounted renderer fixture in `20270101T134912714Z-72615-53w4py`. Trusted browser input painted the movement preview before dispatching an edit. The preview remained active after releasing the first arrow, then disappeared when the timeout emitted one translation. A late release emitted nothing further. The fixture controls the browser clock and verifies the preview using canvas pixels. Its move handler records the renderer dispatch, so proof of durable application persistence still depends on the signed Draw journey.

The native producer and its dependent release jobs remained live at the last chain check. The Pages checkout still served the preview.
