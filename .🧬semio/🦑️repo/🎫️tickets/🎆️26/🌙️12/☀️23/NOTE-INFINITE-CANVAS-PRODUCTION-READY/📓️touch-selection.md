
## Authored link taps

On a touch screen, direct selection picks an unselected block on the first tap. A later tap on a selected block's link opens the destination. Touch multi-select retains selection toggling, and reader links retain direct activation. The link captures eligibility and the destination at pointerdown because the actor can publish selection before the browser compatibility click. Changed destinations and initially unselected presses are prevented. Keyboard activation retains native link behavior.

The controlled Chromium red 20261228T082523657Z-28988-ryb6ab observed trusted pointerdown at empty selection followed by a trusted compatibility click after selection and an unwanted popup. Green 20261228T082551030Z-31611-t2g601 checked author first/second touch, additive mode and reader navigation. Author and reader Tab/Enter also passed in 20261228T082639309Z-36332-70w4b0. All 265 mounted tests passed in 20261228T082542453Z-30717-jfwv57. The extended targeted suite confirmed cancellation when the displayed destination changes between press and click (20261228T082709150Z-39312-ox8q2q).
