# Native Bootstrap Entrypoints

The standalone Bash and PowerShell installation commands delegate to the native bootstrap's `launcher` action. That action prepares pinned Node and Rustup, selects the host C linker, verifies the registered Bun runtime, and uses the same Rust seed compiler as full developer setup. Fleet provisioning now calls this action directly. Go tools used by actual Go projects still belong to the separate tool registry.

Without a destination the Bash action writes to `${XDG_DATA_HOME:-$HOME/.local/share}/semio/launcher/bin` and PowerShell writes to `%LOCALAPPDATA%\semio\launcher\bin`. Both interpret explicit relative paths from the caller's working directory. Repeated preparation preserves an identical executable. The seed installer accepts physical destinations and refuses a symbolic link at the destination executable. The macOS direct wrapper proof confirmed the refusal and the unchanged link. Full developer setup activates the verified generation through the managed installer and stable user entry, including while a previous generation remains in use.

## macOS direct installation

Ran the tracked Bash wrapper with a destination containing a space, no Go or repo on the starting PATH, and a read-only checkout outside ticket scratch. The native arm64 seed reported Bun 1.4.2. A repeat retained its inode, modification time and SHA-256 `017e33de7a7f2332c31f3246c3c4ab7b4603cbc54d001e28fe292784783a9c8d`. Running the wrapper without a destination also produced the seed in the expected isolated XDG data directory and returned Bun 1.4.2. Running the same fleet topology script as enrollment returned `FLEET_NFS_SOURCE='203.0.113.11:/Users/Shared/semio-store'` for the neutral network example.

## Ubuntu ARM64 direct installation

The pristine Ubuntu 24.04 guest began with no Go or repo on the user PATH. The tracked Bash wrapper used pinned Node 24.15.0, installed Rustup 1.29.0 and the complete nightly target set, verified Bun 1.4.2, and compiled and probed the native ELF seed at the explicit destination. SHA-256 `0927e1202d602c124e1f0442249396ce9554626c1147fbd79fcba8aceacb0824`.

## Contract and PowerShell execution

The language-neutral vectors cover omitted destinations and arguments with spaces and Unicode. Bash forwarding agreed with the vectors and an independent SQLite query. The PowerShell source contract verified the same native action, destination and forwarding, both scripts' fleet routes, and the encoding required by Windows PowerShell. The runtime PowerShell vector is present and was skipped because this host has no installed PowerShell or pinned PowerShell distribution in the bootstrap policy. Windows PowerShell execution remains unverified. Five bootstrap tests and eleven focused fleet topology and provision tests passed.
