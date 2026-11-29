# Serve instance component content identity

Serve instance staging formerly hashed only the JavaScript bridge. An unchanged bridge with a rebuilt core wasm kept the previous package and receipt in that instance. The language-neutral fixture reproduces this with a binary core under a nested path and checks the digest against Python hashlib.

The private staging and lazy activation paths now hash the complete bounded browser file inventory, using the existing activation framing for file names, lengths, and bytes. The stage verifies the copied package before it changes the instance's directory or activation receipt. A receipt is reused only when the installed package also matches. The serve, journey, and lazy activation callers await the stage and pass their cancellation signal.

The fixture returned an unchanged verdict before the fix. After the fix, all eight serve-instance tests passed at the long level. The two live Vite servers observed one additional component reload on the rebuilt instance and kept the old core and receipt on the other instance. A direct stage of the actual built procedural package published its full digest and reused the package on a second stage. TypeScript reported no errors in the five touched runtime files.
