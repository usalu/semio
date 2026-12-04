# Private Proof Image Compaction

The private `semio-exec-proof` volume was idle after the release owner detached its two nested images. The parent image had no open-file entries and was detached normally. The initial operation exited after detach because the diagnostic recorder attempted to serialize a path object. The resumed operation independently checked that the image was detached, compacted the original backing file and remounted it with owners enabled.

The remounted volume kept UUID `D81B3B8D-0A7E-4624-B49A-52FC17B50A70` and all five previously recorded Nx and release-state digests. The allocated sparse backing fell from 12,696,207,360 bytes to 9,963,610,112 bytes, recovering 2,732,597,248 bytes. The sample after the operation recorded 20,674,744,320 bytes available on the host. The owner was notified before the next release attempt.
