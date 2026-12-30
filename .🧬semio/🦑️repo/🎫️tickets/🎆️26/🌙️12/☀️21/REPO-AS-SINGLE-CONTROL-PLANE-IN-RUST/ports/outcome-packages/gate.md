# 🚦️ The compiler gate and its Windows program

State 2026-12-23. Read and measured on live; nothing was built.

## Short answer

- **It cannot be built on this Mac without a download.** The pinned Rust toolchain has the Windows standard library (`x86_64-pc-windows-gnu` and `-gnullvm`) and a linker that writes Windows programs (`rust-lld`). Missing are the libraries every Windows program is linked with: `mingw32`, `mingwex`, `msvcrt`, `kernel32` and, for `-gnu`, `gcc`. A link of a small C program stopped on exactly these; a search of the disk found none.
- **On a Windows machine it needs one command and no download**, given Bun and the pinned Rust toolchain: `bun <gate folder>/🚀️ensure/🟦️.ts` from the root. It writes `.cache/rustc-gate/rustc-gate.exe`. That file goes to `📌️entry/rustc-gate.exe`, and `📌️entry/rustc-gate.exe.source-sha256` gets the checksum of source, policy and texts. After `P14-gate.patch` that is `0c979c45a3ccf2e84f0b20f08279e89d59fc8e308681cf61571df3c7c07e86e0`.

## Two findings that matter more

1. **There is no Windows program today.** `📌️entry` holds only the Unix script and the checksum. `.gitignore` excludes `*.exe`, so the program never came into the history. The test "the tracked Windows entry is built from the current source" is therefore red already, without `P14-gate`.
2. **No build uses the gate.** `build.rustc` in `.cargo/config.toml` names the compiler ingress, which refuses every plain `cargo`; its own test pins that. No committed version of the file names the gate. Only the two setup scripts (`🔩️native/🥾️bootstrap/🐚️.sh` and `🔵️.ps1`) build it, and nothing starts it afterwards. Their message "plain cargo commands fail until …" is wrong.

## Recommendation

Remove the gate instead of converting it: the folder `🚦️rustc-gate`, the two places in the setup scripts, the area `rustc-gate` in `🧾️ledger/🔣️policy.json` with its budget, the row in `🧭️test-registration/🧪️tests/orphans.json` and its five places in `📋️exceptions.json`. `P14-gate.patch` is then not needed. If the gate is to stay, the patch can go in as soon as somebody has built the Windows program.
