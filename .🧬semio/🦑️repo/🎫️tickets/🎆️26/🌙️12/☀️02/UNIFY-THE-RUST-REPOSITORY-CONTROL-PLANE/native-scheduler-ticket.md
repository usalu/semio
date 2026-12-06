# Native scheduler ticket lifecycle

The native scheduler ticket joins the existing physical writer and event journal. It validates requests with the authored request schema and binds subscription ownership to the submitting process. It submits or attaches on the same single-flight key, observes fair queue position, publishes heartbeat and progress when due, and distinguishes owner completion from the shared result. Quiescent observations run against the same reducer without entering the writer queue. A required write uses the existing kernel lock, ordered writer admission and Warden observations.

Runner completion requires the original job, ticket, generation and process. A cancelled runner retains its generation until its owned work settles. Cancelling a watcher leaves the owner running, and the final record retains the cancelled watcher’s identity. A watcher whose peer dies can resubmit within the existing policy bound, and never starts the old generation. The attachment notice fences caller retries before publication, including when the final publication check refuses. The public caller receives the owner’s actual result separately from the shared failure outcome so it can preserve the established shared exit 1.

## Independent qualification

The macOS companion suite passed 15 tests, including separate physical tickets observing a shared failure with owner exit 7, watcher cancellation with the original owner continuing, and actual process death followed by one watcher resubmission. The physical lock contention case confirmed wait progress and cancelled before any journal event. The attachment fault case interrupted the final publication check after the caller was fenced and preserved the original owner. The standalone generation-isolation test passed. Eight language-neutral rows were validated by Ajv and reproduced independently with SQLite.

The locked ticket test sources compiled for ARM64 Linux musl and AMD64 Windows GNU. The physical scheduler execution evidence covers macOS.

Cargo resolves the ticket package and its direct validator dependency through the repository workspace. The standalone framework manifest keeps Repo product crates in its existing exclude list, and its lock remains unchanged. The production integration owns the command-specific disk check and public CLI qualification.
