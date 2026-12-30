# Offline browser tool preparation

The native dependency target path previously invoked rustup target add whenever the target was absent, irrespective of authenticated caller authority. It now checks phase.authority.network.offline after probing installed targets and reports the missing target without running installation.

BrowserTools passes authenticated network authority through the original tooling store to prepareBinaryen. Both offline and online paths retain the storage reservation, store recheck, declared partition validation and exclusive Binaryen lease; after its leased presence probe an installed optimizer follows the same receipt and checksum verification. A missing offline installation fails before temporary staging or download; a missing online installation follows the original provisioning path. SEMIO_FLEET_FETCH=off controls fleet fetching and was not itself the authenticated offline authority.

The neutral four-case fixture covers offline and online callers with installed and missing tools. SQLite independently checks the decision matrix. The initial focused runs failed because the new guards were absent. The finished offline test and existing BrowserTools suite passed together (6 tests, 42 assertions) via repo tools exec --light, run 20261229T111547356Z-67230-rb4p4c. No build, bootstrap, real installation, or download was run.
