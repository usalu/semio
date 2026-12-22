# Root Cargo Lock Investigation

The immutable snapshot `b1bcc7994211` descriptor producer refused because it attempted to refresh its read-only root `Cargo.lock`. The live and snapshot lock had the same SHA-256 `eccacddca1df347827ecc7c538ff9c9fe6dc0665dede8c8c2583bc8e316434e8`.

The registered path-only remote ensure route uses `repo cargo --store=shared --configuration=prototype -- metadata --no-deps --offline --format-version=1 --manifest-path /Users/ueli/Documents/semio/Cargo.toml`. With `CARGO_HOME` set to the authenticated repository base registry and `CARGO_NET_OFFLINE=true`, this exited 0 in run `20261221T183004612Z-91545-vxby96`, without changing the lock. The independent full `repo cargo ... metadata --locked --offline --format-version=1 --manifest-path /Users/ueli/Documents/semio/Cargo.toml` failed 101 in `20261221T183029759Z-91901-6127a2`: Cargo cannot update the lock because `--locked` was passed. Thus no-deps success was not an adequate full-resolution proof.

A ticket-local `force-root-lock.ts` invokes the registered `ensureRepositoryCargoLockV1` with `force:true, refresh:false`, the existing workspace lease, repository Cargo home and offline network policy. Its normal path-only owner verifies that no registry or Git source row changes and restores the lock on refusal. One `repo tools exec bun` submission was waiting for host capacity and was cancelled before it began, to avoid competing with active Flow boot PID 92124. No lock mutation or compiler build occurred. The helper is an input for a later admitted attempt; it has not itself been validated to completion. The live Flow run uses its earlier authenticated source cut independently.

## Later recheck

The live lock subsequently changed independently to SHA-256 `8ca7ca4f2bf39a1806c5d201709687ea082537dea47936cf7aaca0cb9db877af`. A new full `repo cargo --store=shared --configuration=prototype -- metadata --locked --offline` recheck was cancelled before admission because its 512 MiB tool query was blocked under the active Flow compiler; it produced no validation verdict and did not mutate the lock. The registered lightweight `repo tools exec --light cargo -- metadata --locked --offline` was refused by the authentic compiler ingress, which requires the `repo cargo` launcher and enforcing store. No guard was bypassed, and the prepared force/path-only owner was not started. The current lock remains unverified until the authenticated query can be admitted.

## Forced owner retry

The coordinator authorized one retry of the genuine path-only forced owner. `repo tools exec bun -- force-root-lock.ts` run `20261221T204725126Z-48579-ab6s2x` did not enter the helper: the capacity gate reported a 1024 MiB minimum and 2968 MiB short on the first observation. The queued request was cancelled immediately without touching the Flow producer. The lock before the attempt was `e8728674d0d09f9e4bab7f2c5dfd77982b4b48c853768d6b109cb08f46b3507a`; there is no new owner or locked-metadata verdict.
