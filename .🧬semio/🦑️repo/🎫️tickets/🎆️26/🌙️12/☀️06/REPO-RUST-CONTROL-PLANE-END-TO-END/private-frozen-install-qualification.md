# 🧪️ Private Frozen Install Qualification

[The install proof runner](private-frozen-install-proof.py) links only the native installation test driver against the available release dependencies. [The qualification harness](private-frozen-install.ts) reads the owned artifact manifest, verifies the exact physical front and dispatcher bytes against the frozen release receipt, and authenticates a canonical Green claim with a private Ed25519 key. That claim binds the release receipt SHA-256 and exact generation. A different receipt pin is refused before probing or publication. The qualification key belongs to the test process.

The real native installer uses an explicit short user-layout directory inside the ticket's generated root, with profile persistence disabled. The test first installs an explicitly single-binary baseline. It then exits abruptly on both sides of the production stable-file replacement. On both exits, the private stable executable still serves the old active generation. Recovery activates the signed target generation. A second installation preserves the same activation, and version and help through the stable file match the immutable candidate's exit status and output at every step.

This passed on macOS arm64 with the available leading frontend and a dispatcher linked from the exact current Rust source. The pair was staged and signed for the fixture. The test removed the private installation and its temporary outputs. A completed frozen producer's separately captured bundle remains the next full qualification input.

## Commands after the combined release settles

Run the private frozen producer with the owned Cargo jobserver capped to one job.

```text
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --run --language=en --jobs 1
```

The runner applies the existing `CARGO_BUILD_JOBS` limit before compiler admission. That bound also disables growth in the owned jobserver. The runner refuses an inherited jobserver when an explicit cap is requested. The no-build `--plan --language=en --jobs 1` check passed.

Pass the returned destination and a retained compatible release dependency archive to the installation proof.

```text
repo capacity run --memory=768 --language=en -- repo tools exec --light python -- '<ticket>/private-frozen-install-proof.py' '<release dependencies>/build' --bundle '<ticket>/🗑️generated/fq-…/release' --language=en
```

The expected bundle contains the frontend, dispatcher, frozen release receipt, and owned build artifact inventory. Use `--fixture-frontend <path>` only to repeat the independent fixture qualification with a pre-existing frontend. No machine installation is required.

## Exact frozen installer driver

The frozen lane contains LLVM 22 bitcode in some crate archives. Apple ld on this host uses an older reader. The pinned Rust LLD can consume the actual bitcode, and the already installed macOS 26 SDK provides the TAPI records it accepts. A scoped link-and-execute smoke verified that combination before preparing the installation driver.

The [proof runner](private-frozen-install-proof.py) can prepare the exact installer driver while its release lane still holds the compiled archives. It resolves the installer's source in that lane's frozen checkout and verifies the exact test selector in the resulting executable. The macOS arm64 driver linked successfully from cut `a7be83fc35a4`. Its binary remains in the ticket's generated root until the actual bundle qualification completes.

```text
repo capacity run --memory=768 --language=en -- repo tools exec --light python -- '<ticket>/private-frozen-install-proof.py' '<release dependencies>/build' --prepare-driver --expected-source '<frozen source digest>' --link-sdk '<installed SDK>' --language=en
repo tools exec --light bun -- '<ticket>/private-frozen-install.ts' --bundle '<verified release destination>' '<prepared driver>' --trace --language=en
```

The optional trace runs after private stable activation and repeat installation. It validates direct and dispatched help parity, the startup phase reports and Unix process identity with the existing Ajv oracle. The installer preparer refused a mismatched source digest before linking in `20261216T065736100Z-52024-jv6bvl`.
