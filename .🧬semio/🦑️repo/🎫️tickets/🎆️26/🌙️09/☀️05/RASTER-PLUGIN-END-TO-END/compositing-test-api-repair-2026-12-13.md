# Compositing Test API Repair

The warm companion compiler reported 24 errors: six missing tiny-skia references, stale single-argument funded-turn closures and missing allocation markers in compositor and stack tests, and stale no-argument RasterStackJob::into_result calls. Test sources now use the current allocation marker and actual funded retirement, the companion's dev dependencies include existing tiny-skia 0.11.4, and its framework lock entry is synchronized. The root-mask module, which contains the new keyless identity fixture test, is mounted by the compositing companion.

No production code was changed in this repair and no compiler was started. The corrected companion and its assertions remain unverified until the coordinator's warm retry.

The warm keyless test compiled but failed in the close wallet: the compositing companion had not installed the heap witness, so a real 392-byte owner allocation was observed as zero. The test companion now installs HeapWitness and the keyless fixture retains one wallet across work and retirement. The expected 3×1 origin [0,0] has two planned layers and two render commands, for total eight semantic steps; its identity-adjustment reference adds four. These assertions await the next native run.
