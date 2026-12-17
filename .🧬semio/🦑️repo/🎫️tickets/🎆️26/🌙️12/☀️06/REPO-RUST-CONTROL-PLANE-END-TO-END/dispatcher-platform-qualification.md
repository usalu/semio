# 🖥️ Dispatcher Platform Qualification

The existing pinned compiler includes target libraries for aarch64 Linux musl, x86-64 Linux GNU, and x86-64 Windows GNU and gnullvm. This macOS arm64 host has no local Linux or Windows executable runner in its available commands. The proof used a 256 MiB admission and the existing target libraries.

| Target | Checked source and evidence |
| --- | --- |
| `aarch64-unknown-linux-musl` | Production MCP front compiled to metadata. The exact dispatcher Unix handoff compiled with the target's `CommandExt::exec`. |
| `x86_64-pc-windows-gnullvm` | Production MCP front and exact dispatcher Windows handoff compiled to metadata. The handoff imported the production Windows Job Object and console adapter. |
| Linux, macOS and Windows artifact fixtures | The exact paired artifact inventories, platform headers, filename suffixes, receipt digests and physical byte extents passed. The Windows receipt verifier accepts `repo-dispatch.exe` and refuses the missing suffix. Ajv agreed on the closed artifact schema. |

[Platform compile runner](dispatcher-platform-proof.py) compiles the full dependency-free MCP front and the exact platform-specific handoff source. The installed frontend selection already has native macOS process qualification. Target linking of the complete dispatcher and Linux and Windows executable runtime smoke remain pending.

## Private frozen producer

Run this from the held original checkout after the combined release lane finishes.

```text
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --run --language=en
```

[Private frozen release runner](private-frozen-release.ts) uses the normal issued `repo-mcp:build:release` operation and the frozen producer's explicit artifact destination. It forces the local source route, turns off fleet fetch, and places the result in a unique ticket `🗑️generated/fq-*/release` directory. The regular public build route retains its canonical output under `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo`. Build prepares the checkout inputs and uses the managed compiler cache. Machine installation is a separate operation.

The required proof is the platform pair `repo` and `repo-dispatch` (both `.exe` on Windows), `release-source.json`, and the one completed Cargo observation of the sealed checkout that binds the pair. The runner independently checks both retained files and prints their digests, exact extents and paths beside the frozen receipt digest. The artifact and built-artifact ownership manifests travel with the output directory.

`--plan --language=en` passed and recorded the private and canonical destinations without starting a compiler. Ten focused Bun tests with 238 assertions passed, covering placement, staging into the private destination, absence of the canonical result in the fixture, and cross-platform receipt proof. The combined held Cargo capture selected only `--bin repo` in the live checkout. Its result qualifies the combined frontend and can contribute compiler cache entries; the private build supplies the missing frozen observation and dispatcher executable.

## Held MCP front link

The [cross-link probe](cross-link-mcp-front.py) compiled and linked the exact retained q9 dependency-free MCP front test executable for `aarch64-unknown-linux-musl` under a 256 MB request using the pinned nightly and rust-lld. A separate Python ELF header check verified the executable type, little-endian 64-bit class, and AArch64 machine code. Its 7,666,208 bytes hashed to `a2ee3182555d819fa4843f759cd12e2300b12de95ded0fff90e0b57d16b19ae3` in `20261216T224204322Z-81683-8mca5i`. The two independent link invocations emitted the same digest. This establishes that the dependency-free MCP front links on the Linux target and leaves execution on Linux pending.

The Windows GNU LLVM target compiled to the link step but failed on missing system import libraries, including kernel32 and ntdll, in `20261216T224123456Z-81176-vrup18`. Both installed Windows target libraries contain the Rust standard library, a small Rust unwind archive, and a startup object. A bounded scan of the installed toolchain, managed tools, and SDK roots did not find a compatible Windows system import set. No third-party SDK was provisioned.
