# Test profile opt-level: proposal for a quiet night build (not applied)

Written 27 December by a1a6. Cost figures are estimates; nothing was measured with opt-level 1.

## Why
Draw's laws run unoptimised code (opt-level 0 of everything). A pointer press takes about 5 s, 500 pencil strokes about 80 minutes.
Pointer commands spend their time pricing and running the maintenance ladder; each command also makes 193 to 194 receiving admissions
of its publication (these are admissions, not maintenance units).

## What it needs
In `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml`:

```toml
[profile.dev.package."*"]
opt-level = 1
```

`"*"` alone is not enough: the hot generic functions are instantiated in draw's crates and in the test crates. Every draw workspace
member needs its own entry too; the eight editor test crates and the session crate already have `[profile.dev.package."…"] debug = 0`
entries, which get `opt-level = 1` beside it:

`semio-s-artifact-draw-drawing-editor-{archive,command,commands,gesture,interaction,surface}-tests`, `…-editor-tests-2`,
`…-editor-tests-3`, `…-editor-session`, plus one entry for each further draw member (`cargo metadata` of the draw workspace lists them).

## Expected (estimate)
- Compile time +30 to 60 % (cold: 48 min becomes about 65 to 80 min), everything rebuilds once.
- More link memory for the test crates (gesture test crate peak at opt 0: 2.4 GB).
- Laws several times faster. Debug assertions and overflow checks stay on.

## Conditions
About 25 GiB free and a capacity gate that is not crowded. Before the build: check that the `--config` selectors of the compiler
admission do not set opt-level themselves (the root `.cargo/config.toml` sets only `debug` for `"*"`).
