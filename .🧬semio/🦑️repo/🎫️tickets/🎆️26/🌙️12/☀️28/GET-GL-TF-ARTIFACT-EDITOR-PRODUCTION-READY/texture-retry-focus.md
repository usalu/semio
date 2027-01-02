# Texture retry focus while loading

When one texture failed while another remained pending, the surface status showed separate Cancel and Retry controls. Activating the focused Retry rebuilt the failed appearance, removed that button, and left focus on the document body while the Cancel control remained. A mounted React test using two independent image decodes reproduced this in run `20270101T055559591Z-14616-0224e2`.

The secondary Retry action now transfers focus to the existing Cancel control before requesting retry only when Retry owns focus. If focus moved elsewhere it remains there. The pre-existing row retirement handler can subsequently restore the prior same-shell target after the remaining work completes. The focused image retry and cache suite passed 14 tests in run `20270101T055645089Z-86060-q1yhat`, including both focus cases. This is a jsdom interaction test, not a full browser rendering test.
