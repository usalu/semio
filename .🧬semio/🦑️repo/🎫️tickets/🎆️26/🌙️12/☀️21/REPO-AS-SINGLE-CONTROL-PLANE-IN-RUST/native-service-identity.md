# 🪪️ Native graph service identity

The service of a checkout is named by its implementation identity. The TypeScript client asks for the sealed door digest (`SEMIO_SEALED_DOOR_DIGEST`); without one it derives a hash of checkout, seal value and service revision (`hostImplementationV1`). The native client answered only for `SEMIO_REPO_SEAL=live`, which the sealed door policy no longer lists, so every native verb fell back.

## ✅️ Reading verbs (`status`): `ports/native-status-identity`

- Answers natively when the mode runs a command and the environment carries a valid door digest. A read starts nothing.
- Without a digest, or with `promote` or an unknown mode, it leaves the read to TypeScript.
- Needs `ports/seal-mode-rust` (`version::runs_sealed`). Uncompiled; the fixture rows pass against the TypeScript identity.

## ⏳️ Starting and stopping verbs (`start`, `stop`): TypeScript until proven

Native `start` may run only when what it spawns is the sealed generation:

1. It reads the installed generation of the door digest and spawns from that generation's folder, never from the live tree.
2. It proves the folder before the spawn: the generation's receipt names the digest it is asked to publish.
3. Otherwise it refuses with a named reason in English and German: no digest, no installed generation, receipt differs, or files changed.
4. A test shows that an edit of the live tree does not change what is spawned.

`stop` follows `start`: it then asks for the same identity.

## ⚠️ Open until then

`identity::implementation` still has the `live` branch. The front door refuses `live`, but a binary called directly with `SEMIO_REPO_SEAL=live` would still `start` from the live tree. The second half removes that branch with `revision.rs` and its rows.
