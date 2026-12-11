# Catalog Encoder Requalification

The authenticated catalog comparison remains unproved. The managed encoder build exited 101: its actual compilation reported E0432 for the actor input wire modules, and the post-failure graph capture independently reported that the authored ticket lockfile could not be updated under `--locked`. The capture contains zero units and does not qualify an executable. The interrupted browser attempt has no successful History handoff.

The current actor-input wire source now publicly declares both `command_page_poll` and `wake_poll`; its caller imports those names and the focused wire test imports them too. This is source-level coherence, not a successful compile. The lockfile root row lists every current direct encoder dependency; the observed lock refusal can still arise from transitive changes. Current SHA-256 values are: manifest `ec505ce39237e0702cff6321e9073bcf86e5126a2596be54016801e7b5a2c6aa`, lock `4dcd8de91c39e798e21e501fe0677ea8319972f45309440a1503d72c88555b23`, and Rust encoder `35fa13be8c9cbb0e699dcf7e83cdc238368466af8af2ee041f86867510645780`.

Once the managed door and its installed Cargo contract match, refresh the authored lock without compiling through the pinned registered Cargo and normal capacity admission:

```text
repo tools exec cargo -- generate-lockfile --offline --manifest-path .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/catalog-workflow-encoder/Cargo.toml
```

This changes the authored ticket lock and can select newer locally cached compatible packages; inspect the lock change and pin its digest before qualifying. `--light` is inappropriate: registry tests classify an unlocked offline lock generation as admitted Cargo work. The managed door was unavailable during this audit, so the proposed command has not been run and may still be refused by its adapter. A safer inert projection, if supported by the pinned nightly and adapter, is a separate generated lock path with Cargo's unstable `--lockfile-path` option and an existing-lock copy; test adapter support before relying on it. It is not a replacement for updating and verifying the authored lock used by the build.

Read-only help from the pinned Cargo advertises no `--lockfile-path` for either `generate-lockfile` or `metadata`; alternate-lock support is unestablished and must not be assumed.

Then submit one ordinary 3072 MiB / one CPU reservation through `repo capacity run`, invoking `repo cargo --store=shared --configuration=prototype --parallelism=1 --capture=<new-ticket-generated-capture> -- build --manifest-path <authored-manifest> --bin catalog-workflow-encoder`. Use only the artifact recorded by a complete successful capture, canonicalize and hash the actual executable, and retain its custody. The authored manifest is required so `CARGO_MANIFEST_DIR` places bundles under the ticket generated directory. The precise build owner and capture flags are documented in `catalog-native-encoder-qualification-dec11.md`.

Focused later checks: `catalog-workflow-encoder.test.ts` validates the neutral Sourcing→Puzzle graph, optional no-input Puzzle genesis, direct crate paths, and typed Kit member declaration using Ajv; `catalog-native-evidence.test.ts` covers the History receipt and owner admission; `📥️input/🧪️tests/🥒️wake-and-command-page-poll/🦀️.rs` and the wire module tests exercise the typed actor wire behavior. These are not a native end-to-end pass. The actual `catalog-native-acceptance.ts` requires a new successful bilingual History receipt, held matching cut, qualified encoder, and policy; it creates fresh bundles, executes both normal Workflow owners, and checks their sealed output via the typed inspector.
