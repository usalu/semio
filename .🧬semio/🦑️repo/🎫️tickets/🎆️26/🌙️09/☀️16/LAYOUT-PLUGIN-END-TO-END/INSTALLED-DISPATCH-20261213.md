# Installed Dispatch Verification

The active release selection is 12c9ca1c14a795fa4e9e6decc479867c6fdb9352e188cd84cc649f6687fe641e. Its pair.json frontend digest 9fe834535a23889bf1bcd3954a1db865a17b5ffd36926b76e662cfbe7607f7fb matches the 69,128,544-byte executable and release-source.json binary declaration. The release-source.json SHA-256 c693bc431909723c5032d2587f7d5593603fc5e24f551ddad0a3e3b261490619 matches pair.json release digest.

The differing dispatch-native.json names the stable public entry's original generation and digest; its digest 86c3763ce29ab00305853933361f3f0ca0a4cf85071728f670f43ef58d89b9b7 matches /Users/ueli/.local/bin/repo. This is intentional: dispatch_installed checks an owned dispatcher exists, then returns the generation selected by current.json. The same code appears in the stable launcher's old source cut be5a45d09d08. The installer preserves a first release dispatcher while activating later release generations, so no dispatch refresh is needed.
