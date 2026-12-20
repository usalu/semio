# 🩹 First Errors of `semio-plugin-interaction` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T18:42:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-decl-viewer-actions -p semio-plugin-decl-media-export-retirement -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:30)

```text
error[E0061]: this function takes 8 arguments but 6 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:30:5
   |
30 |     Query::new(13, generation, identity, Some(stores[0].snapshot_read().unwrap()), Some(stores[1].snapshot_read().unwrap()), Some(st...
   |     ^^^^^^^^^^                 -------------------------------------------------- two arguments of type `u64` and `u64` are missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🦀️.rs:65:12
   |
65 |     pub fn new(request_id: u64, query_generation: u64, document_incarnation: u64, document_generation: u64, identity: LocalInteracti...
   |            ^^^                                         -------------------------  ------------------------
help: provide the arguments
   |
30 -     Query::new(13, generation, identity, Some(stores[0].snapshot_read().unwrap()), Some(stores[1].snapshot_read().unwrap()), Some(stores[2].snapshot_read().unwrap()))
30 +     Query::new(13, generation, /* u64 */, /* u64 */, identity, Some(stores[2].snapshot_read().unwrap()), Some(stores[0].snapshot_read().unwrap()), Some(stores[1].snapshot_read().unwrap()))
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:122)

```text
error[E0061]: this function takes 8 arguments but 6 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:122:21
    |
122 | ...y = Query::new(13, 41, identity, Some(stores[0].snapshot_read().unwrap()), None, Some(stores[2].snapshot_read().unwrap()));
    |        ^^^^^^^^^^         -------------------------------------------------- two arguments of type `u64` and `u64` are missing
    |
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🦀️.rs:65:12
    |
 65 |     pub fn new(request_id: u64, query_generation: u64, document_incarnation: u64, document_generation: u64, identity: LocalInteract...
    |            ^^^                                         -------------------------  ------------------------
help: provide the arguments
    |
122 -     let mut query = Query::new(13, 41, identity, Some(stores[0].snapshot_read().unwrap()), None, Some(stores[2].snapshot_read().unwrap()));
122 +     let mut query = Query::new(13, 41, /* u64 */, /* u64 */, identity, Some(stores[2].snapshot_read().unwrap()), Some(stores[0].snapshot_read().unwrap()), None);
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:205)

```text
error[E0063]: missing fields `document_generation` and `document_incarnation` in initializer of `live::LocalInteractionLiveQuery<_, _, _>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:205:21
    |
205 |     let mut query = LocalInteractionLiveQuery {
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^ missing `document_generation` and `document_incarnation`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:256)

```text
error[E0063]: missing fields `document_generation` and `document_incarnation` in initializer of `live::LocalInteractionLiveQuery<_, _, _>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🧪️tests/📡️live/🦀️.rs:256:25
    |
256 |         let mut query = LocalInteractionLiveQuery {
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^ missing `document_generation` and `document_incarnation`
```
