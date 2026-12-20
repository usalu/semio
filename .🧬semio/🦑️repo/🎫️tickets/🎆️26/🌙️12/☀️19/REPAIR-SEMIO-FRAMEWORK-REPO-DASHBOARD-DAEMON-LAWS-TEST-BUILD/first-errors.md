# 🩹 First Errors of `semio-framework-repo-dashboard-daemon-laws` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T11:05:37Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch -p semio-framework-repo-tickets`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:234)

```text
error[E0599]: no associated function or constant named `restore` found for struct `SessionLog` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:234:44
    |
234 |     let mut restored = replay::SessionLog::restore(&directory, "task");
    |                                            ^^^^^^^ associated function or constant not found in `SessionLog`
    |
note: if you're trying to build a new `SessionLog` consider using one of the following associated functions:
      SessionLog::create
      SessionLog::restore_scanned
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧵️wire/../📼️replay/🦀️.rs:474:4
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:332)

```text
error[E0599]: no associated function or constant named `restore` found for struct `SessionLog` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:332:44
    |
332 |     let mut restored = replay::SessionLog::restore(&directory, "task");
    |                                            ^^^^^^^ associated function or constant not found in `SessionLog`
    |
note: if you're trying to build a new `SessionLog` consider using one of the following associated functions:
      SessionLog::create
      SessionLog::restore_scanned
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧵️wire/../📼️replay/🦀️.rs:474:4
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:350)

```text
error[E0599]: no associated function or constant named `restore` found for struct `SessionLog` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:350:36
    |
350 |     assert_eq!(replay::SessionLog::restore(&directory, "kept").end(), 6);
    |                                    ^^^^^^^ associated function or constant not found in `SessionLog`
    |
note: if you're trying to build a new `SessionLog` consider using one of the following associated functions:
      SessionLog::create
      SessionLog::restore_scanned
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧵️wire/../📼️replay/🦀️.rs:474:4
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:351)

```text
error[E0599]: no associated function or constant named `restore` found for struct `SessionLog` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🏛️laws/../🔬️unit/🦀️.rs:351:36
    |
351 |     assert_eq!(replay::SessionLog::restore(&directory, "dropped").end(), 0);
    |                                    ^^^^^^^ associated function or constant not found in `SessionLog`
    |
note: if you're trying to build a new `SessionLog` consider using one of the following associated functions:
      SessionLog::create
      SessionLog::restore_scanned
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧵️wire/../📼️replay/🦀️.rs:474:4
```
