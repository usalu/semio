# Retained Hub Overlay Floor

`sourceOverlayAllocationV1` reads fixed schema constants: clone admission requires 4 GiB remaining plus metadata and 2% of logical bytes; a non-clone requires 20 GiB plus the full copy. There is no machine profile or quota parameter to lower these thresholds. `withShortLandSourceOverlayV1` requires the source and overlay base to share a device and measures the base filesystem before creating the leased overlay.

`SEMIO_LAND_CACHE` selects a short base when the overlay-volume owner does not take precedence; it does not change the floor or same-device check. A separately provisioned disk would require the captured source and overlay to be on the same approved device with the ordinary source custody and admission checks. This audit found no evidence of an available approved alternative volume or a live held current signed cut there.

The supervisor accepts an explicit retained digest, but requires the private Hub broker to announce that digest and launches the shell against it. Historical staging or success does not establish a current held source, compatible outputs, or a fresh signed browser acceptance.
