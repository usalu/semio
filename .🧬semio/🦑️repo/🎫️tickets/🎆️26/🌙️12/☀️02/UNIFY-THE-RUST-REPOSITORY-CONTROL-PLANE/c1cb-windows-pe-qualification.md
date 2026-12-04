# c1cb Windows PE Qualification

## Exact source and linkage

The complete Repo release linked on macOS ARM64 in 4m 35s. Cargo built the manifest from the held cut `c1cb3be21f14a5d0e660d9121f01ec1cc7eae11f36586e4f436aea7d39cb2d18` using its frozen lockfile `8125a603a81bdf2b223a65c9021df2db8b6137f2b220308568d211c818961e98`. The build used Rust nightly 2026-07-20, target `x86_64-pc-windows-gnullvm`, and the retained LLVM-MinGW 20261202 distribution with Clang 23.1.7 and `-C target-feature=+crt-static`. Cargo named the optimized `repo` binary in its final artifact record for the pinned manifest. Its actual Windows build scripts reported all four first-party generated-source directories. [Build driver](qualify-windows-checkout.py)

The full strict checkout verification independently matched the same digest with zero changed and zero extra paths. It included physical executable classifications and literal link targets.

## PE verification

| Property | Result |
| --- | --- |
| File type | Windows AMD64 PE32+ console executable |
| Entry RVA | `0x1250`, executable section, `mainCRTStartup` |
| File size | 46,236,672 bytes |
| SHA-256 | `05f7d9d64a2551f748ce13b7607b5572a174e2118354489c98efbd9517f54fb9` |
| Imports | 292 named imports across 20 Windows system and UCRT libraries |

LLVM and an independent Python parser agreed on the machine, entry and import table. The image contains the public native test-file route and the native dashboard dispatcher. Required imports include `CreateProcessW`, `GetExitCodeProcess`, `WaitForSingleObject` and the three ConPTY calls. [PE verification driver](verify-dashboard-windows-pe.py) · [Executable](/Volumes/semio-exec-proof/q/.cache/qualification/c1cb3be21f14/windows/t/x86_64-pc-windows-gnullvm/release/repo.exe) · [Machine receipt](/Volumes/semio-exec-proof/q/.cache/qualification/c1cb3be21f14/windows/qualification.json)

## Windows execution

The official checkout peer gate loaded from the c1cb source and used the enrolled local checkout authority. It returned unavailable because macOS holds opens of the shared fleet store pending network-volume consent. A bounded MCP worker query did not yield a readiness result. The gate could not establish an eligible worker, so no Windows task was submitted. Windows runtime verification remains pending.
