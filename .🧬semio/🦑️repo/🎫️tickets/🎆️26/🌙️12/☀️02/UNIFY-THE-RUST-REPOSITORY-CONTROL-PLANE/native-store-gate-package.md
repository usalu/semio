# Framework Store gate package

The CLI compiled the framework Store gate and its localized schema as its own sources. The Windows MSVC release source audit measured 3,149,496 bytes against the authored 3,145,728-byte cap. The framework gate now compiles as the first-party `semio-framework-store-gate` library. Its process-local registry, physical probes, time limits and cancellation behavior are unchanged. The CLI assembles its existing `access`, `en` and `de` response from the gate’s authored texts.

The locked physical audit passed all 362 authored units on each platform with complete generated input evidence. The MSVC CLI library used 190 files, 3,140,148 bytes and 18,157 active lines. The Linux ARM64 CLI library used 187 files, 3,127,360 bytes and 17,795 active lines. The Store gate library used two authored files, 9,751 bytes and 122 active lines on both platforms.

The split library passed all three Rust tests. The shared Bun/Python corpus passed six tests, including a real blocked POSIX file open and caller settlement. Before and after debug frontends ran `repo fleet status --section=broken --json` over the same isolated unavailable Store in English and German. Both returned status 1, the authored localized missing-Store diagnostic and the same JSON after accounting for the observation timestamp. An initial live board probe timed out within its existing five-second reader deadline, so it supplied no healthy-board parity evidence.

The after frontend SHA-256 was `d4b959bc7bc6db6a7685df6f99c1455fb49c0b18f10c07191e667b1974c45d02`. The Store gate extraction and dependency ready-frontier sources were confirmed in managed source seal `5f106a16328b`.
