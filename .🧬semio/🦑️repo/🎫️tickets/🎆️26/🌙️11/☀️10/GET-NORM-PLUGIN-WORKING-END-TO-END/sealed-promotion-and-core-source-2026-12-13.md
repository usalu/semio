# Sealed promotion and current Core source

Run 20261213T015403632Z-36027-uesnyo recorded bootstrap b1757e1ce959 with 18 unpromoted changes and graph snapshot digest f9910f27d43c. Its own output says graph selection reads the snapshot while the command executes on the working tree. At the observed 140-second checkpoint it was still waiting at door.capacity; there was no execution bundle or component snapshot receipt yet.

The current component driver, when invoked with --snapshot-sources, prepares the live component plan and captures a separate checkout after admission unless an existing source authority supplies one. The compiler runtime entry scope captures a source closure rooted at the invocation's codeRoot. These code paths do not prove the still-waiting process has executed the repaired closure; its eventual captured execution receipt or bundle result is needed. The graph digest alone cannot prove this.

The governed promotion route is the explicit candidate run:

`SEMIO_REPO_SEAL=promote repo test-file -- '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/📏️volume/🟦️.ts'`

The focused test already passed in run 20261213T015451511Z-38086-bsg1i9. An earlier explicit maintained-test promotion successfully promoted ten entries. This promotion was not run here. It cannot change the bootstrap of the already running Core process, and competing for current constrained capacity is unnecessary until its observed execution establishes whether a new launch is required. No image reset or process stop is needed by this command.
