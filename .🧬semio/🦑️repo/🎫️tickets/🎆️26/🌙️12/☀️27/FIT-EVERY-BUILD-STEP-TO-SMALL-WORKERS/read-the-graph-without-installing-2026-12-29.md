# 📖️ Reading the graph without installing packages (29 December, 15:10; read in the code, nothing built)

## Why it installs today
- The catalogue of commands gives `show`, `graph`, `affected` and `run` the mark `requires: "dependencies"`. The common start of every command then brings ALL package groups up to date first.
- `package.json` changed on 28 December, 20:05. Since then every graph read on the hub first had to renew six groups, and was stopped before it was through: five times today.

## What a graph read really needs
Two parsers: `typescript` 5.9.3 and `@iarna/toml` 2.2.5. They have a small package of their own (`🚀️bootstrap/📦️parsers`), and the code says of it: "the only dependency scope the graph inference needs". There even is a mode that installs only this one before the graph exists ("closure"). It is switched on for the Bazel tool only.

## Proposal
For commands that only READ (`show`, `graph`; `affected` after a look at it):
1. If both parsers are there in exactly the pinned versions: install nothing, go on, and say in one line that the other packages are stale.
2. If not: install only the group that holds the parsers (today one of six, 13 minutes on the loaded hub instead of more than an hour).
3. Commands that EXECUTE (`run`, tests) keep bringing everything up to date.

## To be proven first
The same graph comes out with the older and with the newer packages. For it speaks that the two parsers are pinned to a version, and that the records of the graph replace the identity of the installed group by a neutral word before they are shared. Against it could be: rules that look whether a package is installed at a place. **If the two graphs differ, the proposal falls.**

The trial: the same handful of projects, worked out once with the group of 19 December and once with today's, records compared byte for byte.

## Also found
- The group with the parsers holds the root of the whole checkout, 140 projects. So any change of the root `package.json` renews it, even if the parsers stay the same. Point 1 is therefore the important one, not point 2.
- The step that writes the input files needs more than a second of processor time a file. Measuring that is still open.
