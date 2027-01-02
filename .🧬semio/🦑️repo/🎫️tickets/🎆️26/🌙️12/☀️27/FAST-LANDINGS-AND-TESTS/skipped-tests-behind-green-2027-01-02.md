# Tests that were skipped while the verdict said green (2 January 2027)

Read: the green verdicts of the test line from 31 December, 11:40, to 2 January, 11:40. 14 lines had skipped tests. Since 11:40 the verdict itself names them ("… | 1 SKIPPED, shown by no run").

| Test file | Skipped | Reason the test names | What it means |
|---|---|---|---|
| carried source, `🎬️program` | 1 | no sandbox can be set inside the line | Ran on the hub outside the line at about 11:39: green (remote-exec). Still open: the two private reads, writing outside and network in the same run, and a run on g1-m10 or g1-m18 |
| carried source, `🚧️fence/🚧️profile` | 1 | the same (`unconfinable`) | In use. remote-exec is asked whether it ever ran with a real fence |
| checkout test, `🚧️fence/🚧️profile` | 1 | the same (`inside`) | In use. Asked, as above |
| remote execution, `🧪️tests/🟦️.ts` | 1 | either "the host sandbox confines an action to its input root" (no sandbox here) or a case that needs a network address | Which of the two is not in the log. The first is the fence of the workers, so it belongs to the same round |
| remote operation, `🧪️tests/🟦️.ts` | 2 | `fleetOutputRepo` is not given (two cases carry that condition) | The cases need a finished native `repo`; by the count, not by name |
| checkout test, `🧪️tests/🟦️.ts` | 2 | `SEMIO_TEST_FLEET_READER` and `fleetOutputActor` are not given | The cases need finished native programs; by the count, not by name |
| build door, `🚶️outside` | 7 and 8 | the list of commands that may wait outside is empty (`commands: []` on live, read 11:41) | Cases of the switched-on door; nothing of it is in use. They must run with a filled list before anybody fills it |
| capacity gate, `🚪️gate` | 1 | only on Windows | Another system |
| tool setup, `🎒️optional` | 1 | the test file is not on live (only in the dashboard stage of 31 December) | To be read before that stage lands |
