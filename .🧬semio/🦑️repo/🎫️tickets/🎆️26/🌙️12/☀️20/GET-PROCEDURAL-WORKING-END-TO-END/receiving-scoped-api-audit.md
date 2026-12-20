# Receiving scoped API audit

Peer g1-m04 receipt `20261220T102049062Z-32110-tat9su` verifies receiving work SHA `8862ecbc9fb58264e788157eececa09f93ef547b5b55a40f96a194d920d27882` and context owned SHA `8c63f5845fb15e0c50457d65cbc2a9d7ab1d1b7d6cdee309f27434eece9f637a`, each identical to live. Its receiving state SHA `aa181a05b6cadbf6b9cb2da446343f8fc01ccd75f2561648185a7bba93edc23a` implements ReceiveScoped. Earlier live state referred to removed ReceiveValue, ReceiveWithWorkValue and ReceiveObserved at its two dispatch matches.

During this audit live state converged byte-for-byte to the g1-m04 peer (fresh comparison `20261220T102112844Z-32666-7msovr`). The peer rejects scoped operations outside their source scope and translates scoped run into ReceiveWithWork while retaining the optional observer inside the scope. A repository Rust search found no other callers of the removed variants. No source was changed or compiled in this audit.

After owner edits, peer comparison `20261220T102145968Z-33365-kwqja6` confirms state matches g1-m04; observed context differs only in equivalent two-argument wrapper versus peer three-argument run closure. Recursive live job Rust scan, including untracked files, finds none of the three removed variants. Recovery callers use existing Recover and RecoverValue and state handles both. This is a source audit, not a compile verdict.
