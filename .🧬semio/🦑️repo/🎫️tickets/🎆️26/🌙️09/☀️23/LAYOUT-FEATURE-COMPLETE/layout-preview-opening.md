# Layout page choices during document opening

The provisional Pages package applied a Page control change after creating a second page in a blank document. The successful action was addressed to `layout-preview` and the Preview's published value changed to the exact new page ID. The following Blueprint check still needed to focus its dock tab before reading the collapsed rail. Run `20261228T150937597Z-36588-oakbrc`.

The same package held the Demo's initial Page 2 choice at the shell's opening gate. Chromium's debugger observed the app read as open and the camera confirmation gate as active, with no guest dispatch. Once the gate became inactive the independent Next Page command applied to Preview and the shell published Page 2. Run `20261228T151142047Z-41794-x6gs8k`. Canvas2D acquisition was disabled in these fixtures because the worker stalled in its independent Canvas2D control.

The opening contract now retains the latest accepted page choice by mounted window and program, alongside its existing tool and utility choices. The neutral fixture covers distinct Blueprint and Preview choices, replacement of an earlier Preview choice, and disposal after the window or program changes. The two retention assertions failed in `20261228T151252853Z-45315-ou6r72`. Both the retention and opening-input suites then passed 19 tests in `20261228T151313366Z-46172-51sr9y`.

Separately, a refused select dispatch now removes only that request's optimistic label. A newer choice remains visible when an older request settles. The neutral fixture reproduced the stale Page 2 label after refusal in `20261228T150836205Z-34119-t35dlh`. The select cases and the existing compact controls passed all 11 tests in `20261228T151009084Z-37729-n86y03`. The compact checkbox assertion uses the component's current minimum target width.

Both source fixes require a new React host build before they reach the Pages checkout.
