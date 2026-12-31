# Superseded Draw preview cleanup

Six generated preview directories from December 28–29 were removed after checking the active run inventory and the current Pages manifest. The active release candidate path, audit notes, fixture sources and current Pages preview were outside the removal list.

- p3 · ac3157e485b24abdaaeee887f4987f0dedcff6db6d570eb68c4f74e2543a45dc · 81,084,416 allocated bytes
- rd1 · fa54d88abd7b3db62ad54175a5b4b2d0864f1052f53620c64c61cd3664b02e60 · 77,033,472 allocated bytes
- rd2 · 5e5b36ecbc92fe8fb2999881f06205cbeba8e5af4e2af7a680e84f8f5fa26e0e · 77,033,472 allocated bytes
- rd3 · 5e5b36ecbc92fe8fb2999881f06205cbeba8e5af4e2af7a680e84f8f5fa26e0e · 77,033,472 allocated bytes
- rd4 · a73625e022250a32b3bb14d4f40191e8349f9a7085d8b0599a69325e252a695f · 77,033,472 allocated bytes
- ug1 · 42ff04f6da84116227fbf94ab15582ec0fd8859932c42b73fb739e8895cb7f1a · 77,033,472 allocated bytes

The filesystem reported 25,903,628,288 free bytes immediately after removal. Disk changes alone do not prove memory admission or production deployment.
