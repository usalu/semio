# Native Directory Parse Repair

Renamed the anchor write error binding in allocateNativeDirectoryV1 to avoid colliding with the earlier case-probe failure binding. Both error paths and close handling remain intact.

Focused directory suite run 20261217T033105466Z-5556-tv0zpl passed 19 tests and 458 assertions. The live repo build tool separately reported a missing reclaim support module and fell back to its stored generation for dispatch; the requested Bun test ran against live source.
