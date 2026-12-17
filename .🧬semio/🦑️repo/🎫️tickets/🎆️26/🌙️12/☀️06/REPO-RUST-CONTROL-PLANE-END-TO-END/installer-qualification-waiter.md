# Successor installer qualification waiter

[The successor waiter](installer-qualification-waiter.py) accepts the exact producer run, frozen source digest, archive witness run and SDK. It waits for both named runs to finish successfully, verifies the archive witness and release receipt against their physical ticket-owned records, and uses the existing held public frontend and private archive proof. Terminal failure, swapped run identities, duplicate custody, modified evidence and a different release source stop the waiter before qualification. The existing q9 waiter retains its recorded inputs and implementation.

Start from the repository root after the q10 producer and archive witness have each written their run record. Set `ticket` to this ticket directory, `producer` and `witness` to those exact run IDs, and `source` to the q10 frozen source digest.

```sh
SEMIO_REPO_SELF_REINSTALL=off repo tools exec --tool=semio --light --language=en python -- -B \
  "$ticket/installer-qualification-waiter.py" \
  --producer-run "$producer" --source-digest "$source" --witness-run "$witness" \
  --sdk /Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk --language=en
```

The proof uses the waiter interpreter directly under a 768 MB Repo reservation, then delegates the SDK link to the authenticated pinned Rust compiler route. The installed-bundle test still uses the normal Repo-managed Bun invocation. Run `20261216T234349478Z-55713-gb9w0g` passed all 12 [portable evidence vectors](installer-qualification-waiter-vectors.json) through the [fixture](installer-qualification-waiter-test.py) and an independent Ajv schema. That run did not start a release or compile a driver.

The normal Repo-issued command also opened the physical SDK and real q9 run records, then refused the failed q9 producer with exit 1 before inspecting the archive or launching either proof. This negative smoke was `20261216T234319003Z-55368-4dgsk7`.
