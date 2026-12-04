# Installed Release Source Custody

The former native installer retained the executable and its digest in `pair.json`. Its activation record named the canonical producer path, whose `release-source.json` could disappear or be replaced by a later build. The current live generation used the original pair format and had no archived source receipt.

New native releases copy the verified source receipt into the same staged generation as the executable. The release pair binds the full receipt SHA-256 and uses a separate identity domain that includes that digest. The same executable from two source cuts therefore produces two immutable generations. The native publisher receives the pinned receipt digest from the shared installation artifact lease and validates the closed receipt, filename, extent and executable SHA-256 before staging. Readers check the immutable receipt against the release pair and the installed executable. Installed proof no longer needs the canonical staging files for a receipt-bound generation.

The first receipt-bound activation prepares and promotes its release-aware stable dispatcher while the old activation still remains selected. A bounded pending dispatcher record lets normal verification recognize the exact promoted binary while the native marker is committed. A retry resolves the same pending record under the normal installer lock. Prototype generations retain their existing identity and publication path. The earlier unbound generation remains readable during the transition and gains no retroactive proof of source.

## Verification

Ten maintained Rust tests passed, including neutral release hashes for all three platform identifiers, identical binary bytes in different release generations, substitutions, and interruptions both before and after the stable binary replacement. The interrupted promotions preserved the prior active generation and resumed through the same installer.

A separate real macOS process test created an isolated user installation, promoted the actual Rust generation publisher, and installed two release generations with the same executable and different source receipts. The ordinary warm verifier and installed-frontend proof read the first archived receipt after canonical staging changed and the second after staging was deleted. An attempted publication using the first receipt digest against the second was refused before activation. Native stable dispatch selected the second generation, and both installed verifiers refused the modified archived receipt. The live user pointer remained at `45a01f1a…` and stable executable SHA-256 remained `33cd26f12e1bde2279da7c156a3abb2b0b2982ebd6f40f1fef2a488ff1f07a0b`.

The isolated process test compiles only the production native generation module. A full optimized release, integrated Windows and Linux execution, and activation of a new live candidate were outside this proof.

## Repeat

```sh
repo --lang=en tools exec --light python -- "$T/build-release-generation-proof.py" \
  /absolute/path/to/pinned/rustc "$G/optimized/release/deps"
SEMIO_TEST_ARTIFACT_DIR=/Volumes/semio-input-proof "$G/release-generation-tests"
repo --lang=en tools exec --light bun -- "$T/verify-installed-release-custody.ts" \
  "$G/custody-prototype" "$G/custody-release" /Volumes/semio-input-proof
```


## Release selector and source receipt agreement

A selector labeled release could point at a prototype pair with no archived source receipt. The earlier real process exited successfully for that case. The installation crate now verifies the agreement in both directions before returning an executable. Bootstrap validates the stored bytes and chooses cold setup for an otherwise intact unreceipted release. The independent installed-frontend proof rejects the same input. Publication reads the prior validated generation under the installer lock for compare-and-replace, so an authenticated new publication repairs the selection without launching the old binary. The private macOS process test first reproduced the bug, then verified refusal, cold bootstrap, repair with an actual release publication, and a second receipt generation. The read-only bootstrap check also chose cold setup on this machine. No public install was performed.

The CLI imports the native generation publisher and dispatcher from a separate Cargo crate. All eleven installation crate tests passed, including the four combinations of receipt presence and selector mode, atomic publication, concurrency and interruption. The 13 installer/release tests passed under a real issued process envelope. Rust metadata compiled for Windows x64 GNU and Linux ARM64 musl and x64 GNU. The locked MSVC unit graph measured 184 files and 17,804 active lines in the CLI and six source files and 706 lines in the installation crate, with no unit reporting source excess. An integrated relink after extraction remains outstanding.

[Private installed process proof](🗑️generated/mislabeled-release-proof-green.log) · [Native tests](🗑️generated/installation-leaf-mode-tests.log) · [MSVC source analysis](🗑️generated/installation-msvc-envelope.json)


## Cold setup with an existing launcher

Cold setup encountered two independent routing problems. On this host the existing private launcher pathname is a symlink, while the seed builder requires a physical destination. The bootstrap now creates a per-invocation seed directory and calls its verified Rust executable directly to install the public generation. The seed exists only for installation, including failure cleanup. A warm installation goes straight through its verified public executable. Explicit launcher installation still uses the caller-selected destination. Bash confines the seed PATH to its child. PowerShell restores its previous PATH before deleting the private directory.

The compiler bootstrap previously required rustup under CARGO_HOME/bin even when the toolchain bootstrap had successfully selected it from PATH. A real reproduction with an empty CARGO_HOME failed to spawn rustup. The corrected lookup finds the managed executable or a tool in an absolute PATH directory; the selected rustup still has to resolve the exact dated compiler. The same reproduction then compiled and ran the real native seed. With the actual machine selector requiring cold setup, the production Bash selector and Node seed builder produced a private executable, reported Bun 1.4.2 from its native probe and removed the private directory. The live public command and launcher were left untouched.

Six shared bootstrap tests passed, including warm, cold and failed-install cases in Bash and PowerShell, with 57 assertions. A final shell-scope replay passed four focused tests with 34 assertions. PowerShell was executed on macOS. The private command fixtures exercise routing, failure and cleanup at the installation boundary. They do not establish native Windows execution or an entire fresh optimised installation.

[Cold public routing checks](🗑️generated/cold-complete-contract.log) · [Final shell replay](🗑️generated/cold-final-contract.log) · [Real native seed](🗑️generated/cold-actual-seed.log) · [Alternate rustup reproduction](🗑️generated/cold-alternate-rustup-red.log) · [Alternate rustup fix](🗑️generated/cold-alternate-rustup-green.log)
