# 🦀️ One crate from start to finish

`crate-from-start-to-finish.py` runs `check` and `test` of `semio-framework-hash` (one source file, no workspace dependency) through the installed `repo`:

1. plan, warm, against the goals 300 ms and 300 MB;
2. first run, which compiles;
3. second run, which must come from the cache with the same key;
4. the same where the system forbids starting any process;
5. a control: an executing run must fail under that ban, else step 4 proves nothing.

```bash
python3 -I crate-from-start-to-finish.py /Users/ueli/Documents/semio <new folder outside the repository>
```

It needs the build slot. `--plan` only plans and compiles nothing. A run that hands over to TypeScript is stopped at once. It writes real entries into the products store, like every run.

Tested only against a pretend `repo` (`crate-from-start-to-finish.test.py`, 8 cases). Never run on the real one: there is no sealed graph. The ban needs macOS.

## Not possible yet: a natively sealed graph does not serve `run`

Read in the live code on 23 Dec, not run. Three locks, all put there on purpose while the native producer lacked inputs (`../graph-without-nx/producer-gap.md`):

| Lock | Where | Effect |
| --- | --- | --- |
| `repo graph --graph-policy=fresh` writes only `.cache/b/g/native` | `script-runtime/native_graph.rs`, `seal_native`; only tests call `publish` | the shared store stays empty |
| plans, task inputs and selections do not look into the private store | `documents/current_assembly.rs:75` (`private_serves`) | `NoLocalGeneration` |
| they refuse a native graph wherever it lies | `documents/current_assembly.rs:79` | `native-inputs-incomplete` |

So after the next install and one native seal, the script stops at the plan and starts nothing. By reading, a graph sealed by the TypeScript producer would serve it.

Decided: the first lock stays. `13-native-plans.patch` replaces the second and third by a rule per kind of target, see `native-plans.md`.
