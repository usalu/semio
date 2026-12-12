# Reviewed rf browser source contract

rf descriptor SHA-256 `f2026fc76f969c16e6348c83057400a4560da974a77e3bca42ad8a58f31002de`, patch SHA-256 `8dd0986871985ea6164515ca46abb6af43e987e972db4d43a3e415c4e1d3c892`. Relative to rd it adds the roof runtime source and changes attachment source and test. The contract binds all 33 staged files, including 21 runtime compiler inputs, preserving both House pins and five reviewed geometry/OS external inputs. Previous contracts remain unchanged.

All 33 live preimages and both House pins matched `20261211T031051392Z-20782-fh407e`; all five external hashes matched `20261211T031127527Z-21509-9c1ow9`. The focused test failed before rf registration (`20261211T031106111Z-21076-n9srvy`); stage, successor and acceptance suites then passed 31 tests and 143 expectations (`20261211T031121366Z-21385-hs4pdi`). This source gate does not establish a held rf cut, new compiler receipt, publication or browser acceptance. No build was started.
