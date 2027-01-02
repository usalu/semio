# Steps that ask for more than 2 GB: what they book and what they really take

2 January 2027, lean-builds. First version 11:21, corrected 11:35 (type checks and the cause at `cargo`).

**In short:** the largest limit of our own making is `cargo`, and its cause is the age of the installed `repo` program. That program demands 3,584 MB before a `cargo` may begin. Since 23 December the code lets it begin with 2,112 (`check`: 1,664) and grow; no Mac has a program with that yet.

## Commands (peaks: the last 16 runs the hub keeps per kind, whole process tree)
| Step | Books MB | Peak, middle | Peak, most | Verdict |
|---|---|---|---|---|
| `cargo check` | at least 3,584 | 767 | 2,036 | demands far too much |
| `cargo test` | at least 3,584 | 723 | 1,275 | demands far too much |
| `cargo build` | at least 3,584 | 2 runs: 81 and 435 | | too few runs to judge |
| Graph plan | not looked up | not trusted, see below | | open; 19 waiting calls |
| `dependencies` (install) | 3,584, at least 2,304 | 1,055 on the hub; 1,809 on the Macs | 3,559 on the Macs | about right |
| `tools setup` | 2,048 | 513 | 1,077 | too much, no one waits for it |
| Large type check | **what it measured, plus a margin**; 3,192 the first time | 2,747 | 3,073 | right. Corrected: I had written "2,048, too little"; that is only the figure the learning is counted against |
| Type check at the gate | **what it measured, plus a margin**; 8,448 the first time, at most what the Mac can give | 4,219 | 5,783 | right, and really large: not for the small Macs by day |
| `run` of a target | 3,584 before learning | 3,234 | 4,115 | really large |

## `cargo`: the proof
- **Trial on the hub, 11:30:** the hub's installed program (22 December) was given an empty project in a private repository, with a ledger of its own and a declared 16 GB. It wrote into the queue: wish 7,680 MB, least 3,584. Those are the very numbers the waiting calls on g1-m10, m15, m18 and m21 show.
- **The code:** on 21 and 22 December the rule set the FULL amount as the least (`policy.rs`, `minimum_megabytes=Some(least)`). The smaller start came with commit `efdf149e663`, 23 December 14:40.
- **The fleet:** the program promoted for the Macs was published on 21 December (`fb1d489b…`). The only later one, 22 December (`be2ef157…`), was withdrawn; the hub still runs it. What is installed on each single Mac I have not read.

## What the smaller start would have brought
52 waiting `cargo` calls since 1 January 14:37 demanded 3,584 MB or more:

| Least | Would have begun while they waited | Middle delay |
|---|---|---|
| 2,112 | 15 of 52 | 12 minutes |
| 1,664 (only right for `check`) | 20 of 52 | 6 minutes |

Most of the others were on g1-m21, which had no room even for that.

Share of seven days in which one `cargo` could begin (no pressure, floor and lane kept free):

| Least | g1-m07 | m10 | m15 | m16 | m17 | m18 | m21 |
|---|---|---|---|---|---|---|---|
| 3,584 (installed) | 12 % | 8 % | 0 % | 4 % | 19 % | 7 % | 2 % |
| 2,112 | 28 % | 28 % | 7 % | 29 % | 39 % | 33 % | 21 % |
| 1,664 (`check`) | 38 % | 37 % | 18 % | 42 % | 47 % | 44 % | 33 % |

## Without a new program
The installed program reads its numbers from the policy. With `fixedMegabytes` of `cargo` at 1,024 instead of 1,536 it demands 3,072 (tried in the private repository). 1,024 is the floor today's code uses for the same thing. More is not possible that way: the other 2,048 is shared with every build step.

## Compile units (from `crates-above-3-gb.md` and `last-step-of-a-component-2027-01-01.md`)
| Step | Preset or limit MB | Measured MB | Verdict |
|---|---|---|---|
| Last link of a native program, never measured | 4,096 | listed ones: `repo` 1,450, `semio_plugin_describe` 768, font packer 114 | one measured row per program cures it; `semio-native-transpile` comes first |
| Library `semio_os_mcp_plugin_runtime` | 3,440 | up to 8,977 | really large |
| Component crate, mathematical / stdio-binary | 3,996 (mathematical) | 4,676 / 4,187 | really large |
| Library stdio-bim / video / media / binary | learned | 4,108 / 3,538 / 3,355 / 3,252 | the split per format waits as a stage (expected 1,950 to 2,750) |
| Libraries docx / pptx | learned | 3,136 / 3,086 | large |
| `semio_plugin_actor_input_decoder` / `_wire` | 2,508 / 2,496 | 3,022 / 2,995 | in every component; a stage waits |

## Limits
- Not twenty by frequency: no Mac publishes how often a step ran. The peaks of commands are the hub's, some weeks old, mostly our own small crates.
- Some `cargo` runs found everything compiled and so stayed small. Eight of the 16 `check` runs took five minutes or more; they peaked at 565 to 2,036 MB.
- The replay knows free memory, pressure and the guard's hold, not the bookings of others that had not used their memory yet. So the true gain is somewhat smaller.
- The smaller start only lets a build BEGIN. A unit that needs more then waits for its own growth.
- The graph readings on record all say "1 second" and twice exactly 8,192 MB. I do not trust them as measurements.
