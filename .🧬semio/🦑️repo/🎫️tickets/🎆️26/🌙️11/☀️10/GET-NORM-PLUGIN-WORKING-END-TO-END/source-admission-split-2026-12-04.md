# Source admission split, 2026-12-04

## Policy
The "14240 bytes" is not a per-file limit. Cargo source admission enforces a per-crate boundary (`[package.metadata.semio.rust-source-boundary]`: maxSourceBytes 262144, maxSourceFiles 32, maxActiveLines 4000) over the whole source closure. Each file read is allowed only the remaining crate budget, so `📖️root-read.rs` (14700 bytes now) was refused because the crate `semio-plugin-instance-app` had only 14240 bytes left. Splitting that file does not help; the crate closure must shrink. The limit was not raised.

## Finding
Another agent was already extracting the close and maintenance ladders from `🧵️instance/📥️staging` and `🔌️plugin-app-impl` into the new crate `🧵️instance/🏁️close-maintenance` (`semio-plugin-instance-close-maintenance`). After that move the app crate closure is 193300 bytes in 11 files (was about 279 KB), below 262144. I made no source edits, to avoid colliding with that work.

## Norm crates
`✏️s/🔌️plugins/📕️norm` and `🌎️hub/🧩️compositions/📕️norm` hold about 12000 .rs files, many over 100 KB (mostly generated tests, mutations, formulas). Their crates declare no boundary of their own; they were not scanned per crate. Only a real build of each crate can show a breach; none was reported.

## Verification
`repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-plugin-instance-app` was queued behind the capacity scheduler (position 1, no verdict yet at the time of writing). The first run's log in the ticket `🗑️generated` folder was wiped by another agent; the relaunch logs to the session scratchpad.
