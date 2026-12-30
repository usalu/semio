# World3d marker drag ownership

The host did not pass the existing surface-drag arm to the vortex marker layer. The corrected neutral fixture attaches its plane to the actual scene group and exposed the missing connection. The host now supplies the arm, previews the returned drag, gates orbit while active and excludes the claimed pointer from host marquee and pick handlers. The existing hook listens at window scope; it now filters move, release and cancellation by the originating pointer and clears an abandoned claim on window release/cancellation. Primary-button eligibility remains owned by the marker handler.

The locale case now exercises the actual compute-status pane with no supported language instead of supplying an English scope.

Focused receipt `20261228T212036960Z-32741-m90qwj`: 2 passed, 51 skipped. The marker case tests foreign pointer isolation, Escape, release and the independent Three.js raycast position and normal; the unsupported-locale case also passes. The earlier red run `20261228T205322218Z-64239-j6aydq` preceded the production connection.

The test models marker handling before host bubbling; it does not prove actual R3F/orbit listener ordering in a native browser. The hook uses window listeners rather than DOM pointer capture. A native interaction witness remains necessary to confirm competing gesture arbitration and capture behavior. No browser or compiler was started here.
