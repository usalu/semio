# 🗃️ The 18 kept dependency generations (read only, 23 Dec about 04:30, nothing retired)

Store `.cache/b/d/m`, 18653 MiB in `j/`. Private bytes equal total bytes in every row (no file has a second hard link); whether APFS clones share blocks was not measured.

| generation | MiB | reason now | holder | born (UTC) | could go once links are honest |
|---|---|---|---|---|---|
| 2284918e | 1725 | current | pointer `.` | 21 Dec 22:48 | no |
| b2b112e7 | 1517 | current | pointer `✏️s` | 21 Dec 21:42 | no |
| 82ef46a3 | 1517 | current | pointer `♻️mit-bestand` | 18 Dec 00:58 | yes, if the pointer moves to what is linked (not if the link moves to the pointer) |
| ec0f0054 | 1517 | current | pointer `🌎️hub` | 18 Dec 00:58 | same |
| 1b92c742 | 1424 | current | pointer `🎓️teaching` | 18 Dec 00:58 | same |
| f8eaebda | 1519 | current | pointer `🏢️semio-tech` | 18 Dec 00:58 | same |
| 07c216e0 | 1517 | consumer (this checkout) | `♻️mit-bestand/node_modules` links into it | 18 Dec 22:11 | yes, if the link moves to the pointer |
| a86a75cb | 1517 | consumer | `🌎️hub/node_modules` | 18 Dec 22:11 | same |
| 7af75b28 | 1424 | consumer | `🎓️teaching/node_modules` | 18 Dec 22:11 | same |
| 9b2b8984 | 1519 | consumer | `🏢️semio-tech/node_modules` | 18 Dec 22:11 | same |
| a9e7944c | 1727 | provider | borrowed by 07c2, a86a, 7af7, 9b2b only | 18 Dec 07:45 | yes, together with those four |
| ba27e1c3 | 1723 | provider | borrowed by 82ef, ec00, 1b92, f8ea only | 18 Dec 00:58 | yes, together with those four |
| 25ae3a1a, 2859440a, 8e1e3cf8, ae5b2726, d7a6445f, ded8ddeb | 1–2 each | unreferenced (unfinished stages) | none | 23 Dec 02:25–02:33 | yes; about 10 MiB in all |

## The disagreement that keeps two sets
For `♻️mit-bestand`, `🌎️hub`, `🎓️teaching` and `🏢️semio-tech` the scope's `node_modules` links (set 18 Dec 23:30–23:33) lead into newer generations than the published pointers (18 Dec 02:38) and the consumer rows name. The checkout runs on one set while the store publishes the other, so both are kept. Making them agree frees one set with its provider: about 7.7 GiB, either way round. Why the links moved without the pointers is not established.

## The six readers
The retention line of run 23760 said `reader 6`. Today the lease registry holds none of the generations, and six generations are now `unreferenced`: the unfinished stages that this run had made itself. So the readers were, by that arithmetic, the run's own holds on its own stages (pid 21325, started 02:13 local). The recorded line is cut before the reader rows, so their pids and times are not on record. Process 21325 is still alive as an `s` MCP server and holds no generation.

## Outcome (23 Dec)
The pointers of the four scopes moved to what is linked and `82ef`, `ec00`, `1b92`, `f8ea`, `ba27` were retired (`proof.txt`, `compare.txt`, `retire-plan.txt`, `retire-run.txt`, `verify.txt`). Free disk 10.70 → 13.56 GiB; 14.49 GiB after the next promotion.
