# 🩹 First Errors of `semio-plugin-original-actor-context` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T12:56:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-original-actor-context -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests -p semio-plugin-instance-natural-publication -p semio-plugin-instance-close-maintenance -p semio-plugin-instance-stores -p semio-plugin-instance-reserved -p semio-plugin-instance-jobs -p semio-plugin-declared-capture-command-tests -p semio-plugin-declared-capture-tests -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-history -p semio-plugin-instance-app`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:80)

```text
error[E0433]: cannot find `admitted_input` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:80:17
   |
80 |  assert!(crate::admitted_input::succession_wire(br#"{"Poll":{"events":[]}}"#).is_none());
   |                 ^^^^^^^^^^^^^^ could not find `admitted_input` in the crate root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:81)

```text
error[E0433]: cannot find `admitted_input` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:81:18
   |
81 |  let pack=crate::admitted_input::succession_wire(&wire).expect("a succession wire is recognized");let slot=RefCell::new(None);
   |                  ^^^^^^^^^^^^^^ could not find `admitted_input` in the crate root
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:85)

```text
error[E0433]: cannot find `admitted_input` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:85:139
   |
85 | ...(),clock,|_|Ok(None),|cx|crate::admitted_input::stash_succession(&slot,&pack,false,false,cx)).unwrap();
   |                                    ^^^^^^^^^^^^^^ could not find `admitted_input` in the crate root
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:90)

```text
error[E0433]: cannot find `admitted_input` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:90:20
   |
90 |  assert_eq!(crate::admitted_input::take_succession(&slot).unwrap(),Some(offered));
   |                    ^^^^^^^^^^^^^^ could not find `admitted_input` in the crate root
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:63)

```text
error[E0599]: no method named `adopt_succession` found for struct `guest_entry::OriginalActorGuestEntry` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/🔁️succession/🦀️.rs:63:36
   |
63 |   if refusal.is_none(){guest.entry.adopt_succession(offered).unwrap();assert_eq!(guest.entry.context.tenure(),Some(offered.successor...
   |                                    ^^^^^^^^^^^^^^^^ method not found in `guest_entry::OriginalActorGuestEntry`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/🦀️.rs:38:1
   |
38 | pub struct OriginalActorGuestEntry{bootstrap:OriginalActorBootstrapReceipt,bootstrap_transition:Option<OriginalActorBootstrapTransit...
   | ---------------------------------- method `adopt_succession` not found for this struct
   |
help: one of the expressions' fields has a method of the same name
   |
63 |   if refusal.is_none(){guest.entry.context.adopt_succession(offered).unwrap();assert_eq!(guest.entry.context.tenure(),Some(offered.successor),"{name}");guest.input=guest.whole();assert!(guest.command(),"{name}: the successor funds the next command");}
   |                                    ++++++++
```
