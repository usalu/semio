# WFC WASI Source Admission Rebaseline

The latest real Grid2D boot reports WFC3D set-slot-positions 29/32 files, WFC2D diff 29/32 and pin-slot 30/32, then refuses Grid2D create-tile at unit 832/931 for 33/32 files. These warnings establish source admission observations, not compilation.

The retained read-only WASI cfg source walkers report WFC3D set-slot-positions 29 files / 50,199 bytes and Grid3D mutation family 28 files / 47,119 bytes, exactly matching their earlier post-split samples; the previously excluded leaf files remain absent from each measured closure. The advisory remaining-WFC scan reports only the known Grid2D create-tile above 32. Current WFC3D create-tile has no standalone package manifest, so this scan cannot claim a distinct create-tile unit passed. Actual plan, features and generated input may differ. No build was started.
