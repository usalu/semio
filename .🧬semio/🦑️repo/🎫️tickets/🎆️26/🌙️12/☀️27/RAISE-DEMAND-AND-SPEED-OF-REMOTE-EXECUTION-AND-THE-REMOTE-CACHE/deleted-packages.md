# 🪦️ Deleted Cargo packages came back into the manifest (27 December)

**Confirmed in the code:** outside shared mode the preparation (`🦀️cargo/🛠️preparation/🟦️.ts:143`) publishes the member list it finds on disk. `healCargoMembershipV1` writes through the same walk; which of the two g1-m22 ran is not known.

**From the journals:** g1-m02 deleted two `🥣️companion` manifests on 23 December, 18:41. g1-m22 listed both again today at 06:39:32 and 10:33:40; the hub removed them at 08:28:58 and 10:37:29.

**`deleted-package-stage`** (after `membership-identity-stage`): a package that is not listed yet is held back when the newest fleet event of its `Cargo.toml` is a delete and the file was not written since. One line with the path, files untouched.

| Case | Behaviour |
|---|---|
| New package | listed as before |
| Deleted leftover | not listed, one line |
| Deleted and created again | listed: the file is newer than the delete |
| Replica cannot be asked | unlisted packages are not added, one line with the reason |
| No replica on this machine | listed as before |

Cost, measured on the hub: 0.1 to 0.4 s for a new package, 0.7 to 1.2 s for the two leftovers; nothing when all packages are listed.

Limits: a leftover that was rewritten after the delete is listed; a leftover already listed stays; a replica that lags behind is not noticed; a devcontainer without access to the store does not add new packages by itself.

Tests in a scratch copy: 10 of 10 green, 3 red without the change; churn 5 of 5. One test in `🧭️membership/🧪️tests` is red with and without the change (old texts in its fixtures). Typecheck and real run are queued. Windows, Linux and a full preparation run were not tried.
