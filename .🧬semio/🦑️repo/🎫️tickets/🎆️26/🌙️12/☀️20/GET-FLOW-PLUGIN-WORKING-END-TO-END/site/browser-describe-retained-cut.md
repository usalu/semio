# Browser descriptor retained source route

The `repo dev browser-describe` wrapper accepts a trailing `--snapshot-root <absolute-path>` and passes it unchanged through the original invocation to `ComponentsScript`, which remains responsible for snapshot custody. Without the option it still asks for `--snapshot-sources`. The root browser capability checks the same argument parser and preserves the full original argv; help and the argument schema document the option.

The retained-path regression first failed against the previous parser (run 20261227T122917646Z-63400-52qif4). Focused tests then passed six tests and 49 assertions, including invocation identity, invalid paths, language-neutral vectors and a SQLite argument oracle (run 20261227T123143460Z-69493-pv5hlj). No descriptor build was started by this task.
