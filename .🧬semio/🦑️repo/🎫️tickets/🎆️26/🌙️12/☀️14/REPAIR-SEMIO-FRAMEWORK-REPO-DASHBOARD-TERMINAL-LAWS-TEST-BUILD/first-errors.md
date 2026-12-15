# 🩹 First Errors of `semio-framework-repo-dashboard-terminal-laws` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T1200`, checked on g1-server at 2026-12-14T17:58:51Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-dashboard-preferences -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🧪️task-filter.rs:14)

```text
error[E0599]: no method named `frame` found for struct `semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🧪️task-filter.rs:14:19
   |
14 |         dashboard.frame(&mut tui);
   |                   ^^^^^ method not found in `semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
  ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📦️packages/🦀️rust/../../⌨️controls/🦀️.rs:66:8
   |
66 |     fn frame(&mut self, tui: &mut Tui);
   |        ----- the method is available for `semio_framework_repo_dashboard_terminal::testing::Dashboard` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `frame` is implemented but not in scope; perhaps you want to import it
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:1:1
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:40)

```text
error[E0599]: no method named `frame` found for struct `semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:40:15
   |
40 |     dashboard.frame(&mut tui);
   |               ^^^^^ method not found in `semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
  ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📦️packages/🦀️rust/../../⌨️controls/🦀️.rs:66:8
   |
66 |     fn frame(&mut self, tui: &mut Tui);
   |        ----- the method is available for `semio_framework_repo_dashboard_terminal::testing::Dashboard` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `frame` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:52)

```text
error[E0599]: no method named `frame` found for struct `semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:52:15
   |
52 |     dashboard.frame(&mut tui);
   |               ^^^^^ method not found in `semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
  ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📦️packages/🦀️rust/../../⌨️controls/🦀️.rs:66:8
   |
66 |     fn frame(&mut self, tui: &mut Tui);
   |        ----- the method is available for `semio_framework_repo_dashboard_terminal::testing::Dashboard` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `frame` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:68)

```text
error[E0599]: no method named `handle` found for mutable reference `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:68:44
   |
68 |     for event in events { flow = dashboard.handle(tui, event); dashboard.frame(tui); }
   |                                            ^^^^^^ method not found in `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `handle` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:229)

```text
error[E0599]: no method named `activate_row` found for struct `semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:229:15
    |
229 |     dashboard.activate_row(&mut tui,index);
    |               ^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📦️packages/🦀️rust/../../⌨️controls/🦀️.rs:74:8
    |
 74 |     fn activate_row(&mut self, tui: &mut Tui, index: usize);
    |        ------------ the method is available for `semio_framework_repo_dashboard_terminal::testing::Dashboard` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `activate_file` with a similar name, but with different arguments
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/📦️packages/🦀️rust/../../../📂️sources/🦀️.rs:77:5
    |
 77 |     pub fn activate_file(&mut self,tui:&Tui,index:usize,selected:usize){self.with_sources(|view|view.activate_file(tui,index,select...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `Controls` which provides `activate_row` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
    |
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:302)

```text
error[E0599]: no method named `activate_row` found for struct `semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:302:15
    |
302 |     dashboard.activate_row(&mut tui,0);
    |               ^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📦️packages/🦀️rust/../../⌨️controls/🦀️.rs:74:8
    |
 74 |     fn activate_row(&mut self, tui: &mut Tui, index: usize);
    |        ------------ the method is available for `semio_framework_repo_dashboard_terminal::testing::Dashboard` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `activate_file` with a similar name, but with different arguments
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/📦️packages/🦀️rust/../../../📂️sources/🦀️.rs:77:5
    |
 77 |     pub fn activate_file(&mut self,tui:&Tui,index:usize,selected:usize){self.with_sources(|view|view.activate_file(tui,index,select...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `Controls` which provides `activate_row` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
    |
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:68)

```text
error[E0599]: no method named `frame` found for mutable reference `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🦀️.rs:68:74
   |
68 |     for event in events { flow = dashboard.handle(tui, event); dashboard.frame(tui); }
   |                                                                          ^^^^^ method not found in `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `frame` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```

## Error 8 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/📂️sources/🦀️.rs:35)

```text
error[E0599]: no method named `frame` found for mutable reference `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/📂️sources/🦀️.rs:35:50
   |
35 |         dashboard.poll_documents(tui); dashboard.frame(tui);
   |                                                  ^^^^^ method not found in `&mut semio_framework_repo_dashboard_terminal::testing::Dashboard`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Controls` which provides `frame` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_framework_repo_dashboard_terminal::testing::Controls;
   |
```
