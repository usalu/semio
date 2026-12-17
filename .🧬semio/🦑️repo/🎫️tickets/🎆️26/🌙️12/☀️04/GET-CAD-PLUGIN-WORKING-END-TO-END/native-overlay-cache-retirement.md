# Native overlay cache retirement

The checkout overlay owner declares `$HOME/.lv.sparseimage` as the sole backing for `$HOME/.lv`. `hdiutil info -plist` confirmed that exact image served the mounted APFS overlay. The `diskimage` process held the active sparse image open. The older `$HOME/.lv.asif` had no attachment or open descriptor, one link, and an unchanged inode, size and timestamp. The historical checkout owner used it for the same generated overlay cache. There is no current fallback to the ASIF file. Independent repository custody documentation describes an earlier retirement of the same retired backing format on a worker.

The [exact maintenance script](📜️retire-detached-overlay-asif.py) acquired the overlay initialization lock, verified the current backing and all overlay markers, checked for open readers, and reverified the individual historical inode before descriptor-relative removal. The preview left available bytes unchanged. The retirement removed only inode 183693724, which reported 27,852,226,560 allocated bytes. Actual available host bytes rose from 6,049,869,824 to 33,902,645,248. The current `$HOME/.lv.sparseimage` remained mounted at `$HOME/.lv`. No image was detached or compacted.

The next ordinary CAD React prototype launch entered managed admission on port 16320. Its native lane and browser assertions still require their own terminal proofs.
