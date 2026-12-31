# R334 system WebKit IFC4 depth verification

PASS in managed run `20261230T090955877Z-59834-nk9rn6`, exit 0. The authenticated site manifest was `4c99762b258297ee75bdec03c686a7a713efdaf4d2f148d56d6925768da110fb`; system WebKit reported AppleWebKit/605.1.15.

The probe loaded the authentic IFC4 Psets fixture (SHA-256 `0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78`), selected entity 512, and entered German `4,5`. It verified the exact #509 depth replacement, edited/original/edited history, a changed populated raster, and a native WebKit download compared to both the exported Blob and independently constructed expected bytes. The edited bytes hashed to `2d5dae136248b0cd79e07c90bc714fb880ffbbdcd37a7f2419a0b3adb220f3c7`. The host used a nonpersistent store and a loopback-only origin.

The single normal managed reservation waited approximately 620 seconds before admission; capacity blocker `g1-m18-1325` records the delay. Earlier nested-reservation attempts were cancelled before launch. The ticket-local driver launched the host directly under the one managed reservation. The host emitted a sandbox extension diagnostic after export, but the native download and byte assertions passed and the process exited 0.
