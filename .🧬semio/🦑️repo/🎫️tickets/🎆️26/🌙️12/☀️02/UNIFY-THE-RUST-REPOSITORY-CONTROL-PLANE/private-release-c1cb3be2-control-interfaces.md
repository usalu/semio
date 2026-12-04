# Private Release CLI and MCP Qualification

All 13 public interface groups passed on macOS against the registered release. The binary SHA-256 was `0fd9a752a69a2e161fe37e3cb927302c099a2d29797121080df7ef6a243ad431`. Its adjacent release receipt hashed to `6cf57cff627e901a9e186523d11e2e1030ce496029f34a4753e41b2f0b91a328` and bound Source `c1cb3be21f14a5d0e660d9121f01ec1cc7eae11f36586e4f436aea7d39cb2d18`. The driver re-read the same binary and receipt after the tests.

| Interface | Public process evidence |
| --- | --- |
| Localized command help | 7 tests, 344 assertions |
| Build query rendering | 2 tests, 41 assertions |
| Authenticated Graph worker | 9 tests, 150 assertions, including exact bytes, scope and cancellation |
| Guarded Bun | Direct runner parity for successful selection and exit 1 when no test matches. The public profile confirmed the native guard. |
| Registered tool dispatch and native inventory | Dispatch passed, plus 32 live registry cases across English, German, text and JSON |
| Route catalogue | Public CLI, localized JSON, Ajv and official MCP agreed on all 33 routes |
| Official MCP client | 78 advertised tools, 71 build tool entries, valid and invalid pagination via the SDK, and asynchronous tool task through result |
| Test-file MCP | German authored case and English suite/plain selection agreed exactly with public CLI plans |
| MCP workspace roots | Official SDK verified external working directories, root scope changes and explicit/environment/local priority |
| MCP tickets | A private isolated ticket opened, closed and reopened through MCP with each saved state verified |
| CAS status | Physical usage observation, English/German text, exact JSON, role records and refusal cases |
| Startup | Seven successful runs each. The strict benchmark reported 4.1 ms for help and 4.3 ms for version, against the 25 ms wall budget. |

The SDK and JSON oracle used a separate physical package stage. The package helper checked 102 archives against SHA-512 entries in the private checkout's unchanged Bun lock. The direct clients used pinned Node 24.15.0, Bun 1.4.2 and CPython 3.14.4. Each CLI or MCP child still ran the exact published executable through its public entry. Authored Bun suites ran from 3,361 unchanged files checked against the registered Source roster. The separate stage supplies the namespace policy, workspace manifests and physical package links needed to run tests without modifying the release checkout.

The first exact run passed 12 groups. The independent Bun stage was missing the namespace declarations needed by ordinary public tool dispatch. After adding those actual declared inputs, all 13 groups passed on the same release binary and receipt. No product source, release checkout source or stable installation was changed for this qualification. The matrix applies to this macOS private release. It does not assert native execution on Windows or Linux.

[Interface driver](verify-control-interfaces.py) · [Receipt-bound fixture stage](prepare-control-interface-source.py) · [Exact result](🗑️generated/routes/private-release-interface-c1cb3be2-final.log)
