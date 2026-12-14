# Native cleanup process guard

The guard test failed because it read and executed the deleted TypeScript cleanup command. The current native command decodes the closed entry and observes process commands through `Tools`, whose interface has no process termination capability.

The TypeScript guard now validates the same language-neutral fixture with the repository schema validator and Ajv, checks its no-signal expectations with SQLite, and inspects the actual native command and injected tool boundary. The native test uses the same fixture for entry parsing and runs the actual command in dry and normal modes using a fake `Tools` implementation and disposable roots; the fake admits only the two authored script calls and has no process signalling port.

The revised guard was red before the native test existed in `20261213T173013561Z-38374-ksan2u`; it then passed three tests and 24 assertions in `20261213T173038166Z-38864-4djeml`. No real cleanup, process signal or Rust build was run. The new Rust test has not yet been compiled or executed and needs its focused repository Rust test when the release permits.

Changed `🧪️tests/🧼️workspace-cleanup-stray-processes/🟦️.ts` and `🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/🦀️.rs` under the repo product.
