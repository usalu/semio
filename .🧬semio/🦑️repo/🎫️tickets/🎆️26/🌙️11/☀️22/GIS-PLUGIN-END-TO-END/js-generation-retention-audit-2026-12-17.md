# JavaScript Generation Retention Audit

Read-only inspection of `.cache/b/p/m/.gis-current/b/d/m` found each of the six `j` directories is the current generation of a distinct scope pointer. The sole consumer record names the shared checkout and all 327 recorded checkout links physically resolve to their recorded generation. Each pointer's retired list is empty.

| Scope | Generation prefix | Matching links | Receipt required scopes |
| --- | --- | ---: | --- |
| `.` | `0b4372cf46a543e4a28b` | 135 | `.` |
| `✏️s` | `2242579802f951f24f69` | 171 | `.`, `✏️s` |
| `🌎️hub` | `ad44ba05a95938e514b2` | 8 | `.`, `✏️s`, `🌎️hub` |
| `🎓️teaching` | `319660908815ccdf1ee8` | 7 | `.`, `🎓️teaching` |
| `♻️mit-bestand` | `de1eebaf734c8786f11e` | 4 | `.`, `♻️mit-bestand`, `✏️s` |
| `🏢️semio-tech` | `89c7473e79e2369270b5` | 2 | `.`, `✏️s`, `🏢️semio-tech` |

Each corresponding scope receipt records its source package profile and required scope closure. The captured runtime is Bun 1.4.2, Node 26.3.0, Darwin arm64. The inspection script prints full generation IDs, pointer names, scope profile hashes and runtime receipt details. Pointer `bytes` are recorded accounting figures and are not a physical free-space estimate.

The canonical dependency collector's `planDependencyGenerationRetirementV1` excludes current, held and bound generations even under pressure. Thus none of these six is eligible under the observed pointers and links. Unlinking or deleting any would affect the shared checkout and is not supported by this observation. No owner selection defect was established. No build, deletion or cache mutation was performed; the script and report are ticket inputs only. Facts are a point-in-time observation and may change under concurrent work.
