# Entry debug incremental retirement

The ticket's entry cache contained several gigabytes of compiler working files. The dashboard and compiler lanes confirmed they had finished work in these profiles and needed the linked libraries and test executables. Process inspection found no active Cargo or rustc. [Retirement tool](retire-aged-entry-incremental.py)

The preview and retirement acquired the Cargo build, artifact where present, and legacy profile locks for the host, Linux ARM64, Windows x64, and Linux x64 debug profiles. Each removed session was a physical Cargo incremental directory whose contents were all older than 90 minutes. Each selected directory was renamed to ticket-owned retirement space under the locks before removal.

| Profile | Sessions | Allocated bytes |
| --- | ---: | ---: |
| Host debug | 230 | 2,277,187,584 |
| Linux ARM64 musl debug | 319 | 2,078,924,800 |
| Windows x64 GNU debug | 187 | 908,558,336 |
| Linux x64 GNU debug | 0 | 0 |
| Total | 736 | 5,264,670,720 |

Measured physical free space increased from 3,020,476,416 to 8,058,793,984 bytes, a gain of 5,038,317,568 bytes. The subsequent system volume sample gave 7,869,692 KiB available. The dependency caches, linked tests, historical executables, and fixtures were outside every selected session. The compiler lane's required serde_json library remained present after the locks were released.
