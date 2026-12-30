# DWG editor export owner

Restored the missing DWG editor export manifest for the existing export, DXF and outline source modules. Production and test dependencies follow their actual imports and the existing DWG lock package entry. All six direct framework dependency paths resolve to their named packages.

Cargo metadata now proceeds past that manifest but refuses missing edit-foundation (run 20261226T171711215Z-43896-z3cdhi). The editor interaction-support and edit-foundation directories are absent; the viewer source exists but its package manifest is absent. Those separate extractions remain incomplete, so no complete metadata or compilation result is claimed.

The three remaining DWG workspace owners (viewer, editor support, edit foundation) appeared from concurrent work at 17:21:33 UTC. An inventory found no missing workspace member manifests, and Cargo metadata --offline --locked --no-deps passed (run 20261226T172641201Z-73691-rxnpr4). This establishes manifest resolution, not compilation.
