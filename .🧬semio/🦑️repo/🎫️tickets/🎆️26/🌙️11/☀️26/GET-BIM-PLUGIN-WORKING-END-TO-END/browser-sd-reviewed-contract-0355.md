# Reviewed sd browser source contract

sd descriptor SHA-256 `c7b45a235d5ccc25987a99e5e9666bfb0a4d3172743ee2b7df19d6c0af3543c3`, patch SHA-256 `31485b68f1669580e73e1a61f69a52cfd24ad5f3aeba11e7a2382d1e59626429`. Relative to rz it adds quantity and opening-frame runtime and unit-test files without changing earlier postimages. The gate binds all 40 staged paths, including 26 runtime compiler inputs, preserving both House pins and the nine reviewed geometry/OS external inputs. Historical contracts remain unchanged.

All 40 live preimages and both House pins matched `20261211T035505923Z-61262-2scfq2`; all nine external hashes matched `20261211T035553434Z-61961-9iudpp`. The new test failed before registration (`20261211T035520347Z-61466-yh54z0`); the focused stage, successor and acceptance suites then passed 31 tests and 200 expectations (`20261211T035545065Z-61814-5qp2gp`). This does not establish a held sd cut, compiler receipt, publication or browser acceptance. No build was started.
