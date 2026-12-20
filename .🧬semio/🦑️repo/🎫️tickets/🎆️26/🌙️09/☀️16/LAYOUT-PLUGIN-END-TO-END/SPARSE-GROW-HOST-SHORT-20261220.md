# Sparse Grow Host Shortage

The retained Layout launch encountered an absent `nativeImageSparseGrowHostShortV1` export in image silence. The cleanup command invokes it only after an owned `hdiutil resize` fails and a fresh host free-space measurement succeeds. Sparse-image policy documents that `hdiutil` reports status 22 when its requested size exceeds free host bytes.

The sparse owner now classifies that failure only when the error has the expected exit status, both byte counts are valid integers, and measured free bytes are below the requested filesystem bytes. Silence reexports the function. Other failures preserve the original error; existing storage admission, cleanup authority and image operations are unchanged.

A focused Bun test first reproduced the absent export, then passed seven cases covering status, shortage boundary, unrelated errors and invalid measurements. No image was created, mutated or attached.
