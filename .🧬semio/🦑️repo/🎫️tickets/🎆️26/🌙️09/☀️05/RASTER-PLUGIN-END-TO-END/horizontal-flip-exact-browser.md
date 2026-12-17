# Horizontal Flip In Normal React

Headed Chromium run `20261213T184801874Z-30621-9eru9i` on port 6186 exited zero. It imported an asymmetric 32 × 32 RGBA PNG via the public chooser, selected Imported Image, and applied Flip Horizontally through Inspection. Independent Sharp PNG decoding and the coordinate permutation x → 31 − x matched the complete 512 × 512 export. Undo restored the complete original and Redo restored the complete flipped image.

The public editable archive reopened in a fresh React context with the same flipped pixels and layer asset. Flipping again recovered the original pixels and Undo recovered the saved flipped state. Original and reversed PNG SHA-256 digests are e9091e8b95ee40fbb5a12bb67d985f8cbcf9c59560bab24b08c66697a9e32eff and 068a3cf1464f031d94e788d5ee5bf880c7bb99a2cd62c499d660a5957a736f29. The browser closed after verification. [Probe](horizontal-flip-exact-browser.ts)
