# 🩹 First Errors of `semio-os-store-one-item-batch` (tests)

Workspace `Cargo.toml`, revision `stage-resume-gap-20261225T034240-990aab`, checked on g1-server at 2026-12-25T07:11:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-folder -p semio-os-store-sync-native -p semio-os-store-sync-tests-3 -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Landings That Probably Broke It

- agent:  (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs:1008)

```text
error[E0063]: missing field `superseded` in initializer of `lifted_one_item_publication::ArtifactStoreBatchStage<(), ()>`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs:1008:23
     |
1008 |         let mut stage=ArtifactStoreBatchStage::<(),()> {
     |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `superseded`
```
