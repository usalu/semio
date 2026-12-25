# 🩹 First Errors of `semio-s-fem-analyses` (tests)

Workspace `✏️s/Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m17 at 2026-12-25T11:00:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/Cargo.toml --jobs 4 -p semio-s-spatial-kernel-semio-invoke -p semio-s-spatial-kernel-semio-mesh-export -p semio-s-spatial-kernel-semio-session -p semio-s-spatial-kernel-semio-session-component -p semio-s-spatial-kernel-semio-operator-registration -p semio-s-fem-static -p semio-s-fem-algebra -p semio-s-fem-formulation -p semio-s-fem-model -p semio-s-fem-elements2d -p semio-s-fem-payload-turns -p semio-s-fem-sparse-subspace -p semio-s-fem-sparse -p semio-s-fem-sparse-pcg -p semio-s-fem-sparse-ldlt -p semio-s-fem-mesh -p semio-s-fem-mesh-derived -p semio-s-fem-test-support -p semio-s-fem-analyses -p semio-s-fem-analyses-model -p semio-s-fem-analyses-assembly -p semio-s-fem-elements3d -p semio-s-imperative -p semio-s-imperative-extension-sdk`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔬️unit/🥓️static-solve-and-rejection-laws/🦀️.rs:105)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔬️unit/🥓️static-solve-and-rejection-laws/🦀️.rs:105:18
    |
105 |     let result = modal(&model, 3).expect("modal solves");
    |                  ^^^^^----------- argument #3 of type `&solver_settings::SolverSettings` is missing
    |
note: function defined here
   --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🦀️.rs:667:8
    |
667 | pub fn modal(model: &AnalysisModel, count: usize, settings: &SolverSettings) -> Result<ModalResult, FemError> {
    |        ^^^^^                                      -------------------------
help: provide the argument
    |
105 |     let result = modal(&model, 3, /* &solver_settings::SolverSettings */).expect("modal solves");
    |                                 ++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔬️unit/🥓️static-solve-and-rejection-laws/🦀️.rs:150)

```text
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
   --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔬️unit/🥓️static-solve-and-rejection-laws/🦀️.rs:150:29
    |
150 |         let critical_load = buckling(&model, &reference_case, 1, [0.0; 3]).expect("buckling solves").factors[0] * p_ref;
    |                             ^^^^^^^^-------------------------------------- argument #5 of type `&solver_settings::SolverSettings` is missing
    |
note: function defined here
   --> 🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🦀️.rs:726:8
    |
726 | pub fn buckling(model: &AnalysisModel, reference_case: &LoadCase, count: usize, gravity: [f64; 3], settings: &SolverSettings) -> Re...
    |        ^^^^^^^^                                                                                    -------------------------
help: provide the argument
    |
150 |         let critical_load = buckling(&model, &reference_case, 1, [0.0; 3], /* &solver_settings::SolverSettings */).expect("buckling solves").factors[0] * p_ref;
    |                                                                          ++++++++++++++++++++++++++++++++++++++++
```
