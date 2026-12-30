# Containing lock reconciliation

Seven affected existing lockfiles failed offline dependency resolution: writer artifact and presentation require locked chrono 0.4.46; animate bridge lacks multiversion; BIM model lacks acadrust; reasoning wires and DAG lack fdg-sim; semio artifact lacks docx-rs. The exact paths and failures are in `🗑️generated/norms-production/xlsx-containing-updates.log`.

A 512 MB admitted online `repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path <writer artifact Cargo.toml>` updated the crates.io index successfully and refused to update the stale lock, as intended. No Cargo compilation ran. Targeted `repo cargo ... update --workspace --manifest-path <workspace>` is the existing narrow update route; run only after the final dependency graph is ready and verify that unrelated locked package versions do not change.

## Result

After the final registry graph was confirmed, all seven targeted online `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path …` commands succeeded under 512 MB admission. TOML comparison against the pre-update inventory confirms that every external registry package identity and version is unchanged in every lockfile. Each contains all seven new XLSX local owners. No compiler ran.

- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
