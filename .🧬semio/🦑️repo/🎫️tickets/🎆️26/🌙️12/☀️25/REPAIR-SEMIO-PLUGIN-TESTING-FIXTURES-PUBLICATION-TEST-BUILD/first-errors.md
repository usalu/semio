# 🩹 First Errors of `semio-plugin-testing-fixtures-publication` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T12:22:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-describe-emitter -p semio-plugin-describe-stage -p semio-plugin-document-media -p semio-os-artifact-access -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧰️fixtures-publication/../../🧪️tests/📢️publication-fixtures/../📢️publication-fixtures-presence/../../🧪️testing/📢️publication-fixtures/👥️presence/🧬️mutations/📝️change-publication/🧪️tests/🧪️sum-law/🦀️.rs:7)

```text
error[E0433]: cannot find `protocol_laws` in `os_spr`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧰️fixtures-publication/../../🧪️tests/📢️publication-fixtures/../📢️publication-fixtures-presence/../../🧪️testing/📢️publication-fixtures/👥️presence/🧬️mutations/📝️change-publication/🧪️tests/🧪️sum-law/🦀️.rs:7:34
  |
7 | ...   semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&PublicationPresenceMutation::from(ChangePublicationPre...
  |                                ^^^^^^^^^^^^^ could not find `protocol_laws` in `os_spr`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧰️fixtures-publication/../../🧪️tests/📢️publication-fixtures/../📢️publication-fixtures-transient/../../🧪️testing/📢️publication-fixtures/🫧️transient/🧬️mutations/📝️change-publication/🧪️tests/🧪️sum-law/🦀️.rs:7)

```text
error[E0433]: cannot find `protocol_laws` in `os_spr`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧰️fixtures-publication/../../🧪️tests/📢️publication-fixtures/../📢️publication-fixtures-transient/../../🧪️testing/📢️publication-fixtures/🫧️transient/🧬️mutations/📝️change-publication/🧪️tests/🧪️sum-law/🦀️.rs:7:34
  |
7 | ...   semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&PublicationTransientMutation::from(ChangePublicationTr...
  |                                ^^^^^^^^^^^^^ could not find `protocol_laws` in `os_spr`
```
