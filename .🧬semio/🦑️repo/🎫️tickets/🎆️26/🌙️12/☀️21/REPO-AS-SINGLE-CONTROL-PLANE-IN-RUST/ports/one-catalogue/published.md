# What repo offers agents

Effects: R reads, W writes, D deletes or overwrites (destructive hint), REMOTE reaches another machine or service, PERSON needs a person.
Not counted as REMOTE: the event posted to the coordinator when `COMPOSE_SERVER_ADDR` is set, and the replication of the shared tree itself.

## Domain commands

| Command | Effects | Agents | Why |
| --- | --- | --- | --- |
| mcp | R W REMOTE PERSON | no | This is the MCP server itself. |
| graphql | R W D REMOTE | no | An arbitrary document can change anything; each operation has its own typed tool. |
| test | R W | test | runs the named tests; writes their outputs |
| ticket change | R W REMOTE | ticket_change | edits one ticket and its issue |
| ticket open | R W REMOTE | ticket_open | creates one ticket and its issue |
| ticket close | R W REMOTE | ticket_close | closes one ticket and its issue |
| ticket reopen | R W REMOTE | ticket_reopen | reopens one ticket and its issue |
| ticket purge-artifacts | R | ticket_purge_artifacts | plan only: `apply` is removed from the tool |
| ticket list | R | ticket_list | reads only |
| ticket show | R | ticket_show | reads only |
| ticket files | R | ticket_files | reads only |
| todo create | R W | todo_create | adds one todo |
| todo change | R W | todo_change | edits one todo |
| todo delete | R W D | todo_delete | removes one todo |
| todo search | R | todo_search | reads only |
| todo watch | R W | no | Records file changes until it is stopped; listings start it where it is needed. |
| todo list | R | todo_list | reads only |
| goal change | R W REMOTE | goal_change | edits one goal and its milestone (CLAUDE.md lets agents do this only when told) |
| goal open | R W REMOTE | goal_open | creates a goal and milestone (only when told) |
| goal close | R W REMOTE | goal_close | closes a goal (only when told) |
| goal reopen | R W REMOTE | goal_reopen | reopens a goal (only when told) |
| goal list | R | goal_list | reads only |
| goal tree | R | goal_tree | reads only |
| blocker report | R W | blocker_report | appends to the blocker log |
| blocker confirm | R W | blocker_confirm | appends to the blocker log |
| blocker triage | R W | blocker_triage | appends a coordinator decision |
| blocker resolve | R W | blocker_resolve | appends to the blocker log |
| blocker list | R | blocker_list | reads only |
| blocker show | R | blocker_show | reads only |
| contributor add | R W PERSON | no | Who belongs to the project is decided by people. |
| contributor remove | R W D PERSON | no | Who belongs to the project is decided by people. |
| contributor list | R | contributor_list | reads only |
| folder create | R W | folder_create | makes one folder |
| folder move | R W D | folder_move | moves a folder and rewrites references; lists the affected files and refuses under another agent's claim; needs `--confirm` |
| folder delete | R W D | folder_delete | deletes a folder of the shared tree; lists the affected files and refuses under another agent's claim; needs `--confirm` |
| folder list | R | folder_list | reads only |
| file create | R W | file_create | makes one file |
| file move | R W D | file_move | moves a file and rewrites references; lists the affected files and refuses under another agent's claim |
| file delete | R W D | file_delete | deletes a file of the shared tree; lists the affected files and refuses under another agent's claim |
| file list | R | file_list | reads only |
| section create | R W | section_create | adds a section |
| section move | R W | section_move | renames a section |
| section delete | R W D | section_delete | deletes a section; lists the affected files and refuses under another agent's claim |
| section integrate | R W | file_integrate | moves a file into a section |
| section extract | R W | section_extract | moves a section into a file |
| section list | R | section_list | reads only |
| move | R W D | move | moves an artifact; the source disappears; lists the affected files and refuses under another agent's claim; `--confirm` for a folder |
| integrate | R W D | integrate | folds a file into another; the source disappears; lists the affected files and refuses under another agent's claim |
| extract | R W | extract | moves a section into its own file |
| rename | R W D | rename | rewrites a token across files; lists the affected files and refuses under another agent's claim; `--confirm` for more than one |
| sync github | R W D REMOTE PERSON | no | Rewrites the tracker at once (closes issues, removes labels and milestones); a person decides that. |
| sync management | R W D REMOTE PERSON | no | Rewrites the tracker at once (closes issues, removes labels and milestones); a person decides that. |
| search | R | search | reads only |
| list | R | list | reads only |
| query | R | query | reads only |
| tree monorepo | R | tree_monorepo | reads only |
| tree goal | R | tree_goal | reads only |
| tree statute | R | tree_statute | reads only |
| tree territory | R | tree_territory | reads only |
| export | R W | export | appends the export to the named file |
| hook | R W | no | Called by the hooks of agent clients with their payload on standard input. |
| mermaid loc-by-technologies-bundles-folders-files | R | mermaid_loc_by_technologies_bundles_folders_files | reads only |
| mermaid loc-by-contributors | R | mermaid_loc_by_contributors | reads only |
| mermaid loc-by-language | R | mermaid_loc_by_language | reads only |
| loc | R | loc | reads only |
| technology | R | no | Prints the help of the group; technology_list and technology_tree read. |
| technology list | R | technology_list | reads only |
| technology tree | R | technology_tree | reads only |
| technology generate | R W | technology_generate | writes the documents of one technology |
| bundle list | R | bundle_list | reads only |
| bundle tree | R | bundle_tree | reads only |
| analyze | R | analyze | reads only |
| entity-emojis | R | entity_emojis | reads only |
| configure | R W PERSON | no | Installs git hooks, a persistent change of the machine that a person decides. |
| os | R W REMOTE | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| semio | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| cpp | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| commit | R W REMOTE PERSON | no | Commits, tags and pushes belong to the single archivist and act for a person. |
| micro-commit | R W REMOTE PERSON | no | Commits, tags and pushes belong to the single archivist and act for a person. |
| agents | R W PERSON | no | Writes AGENTS.md files, which agents must not edit. |
| setup | R W REMOTE PERSON | no | Provisions the machine (toolchains, hooks, containers); a person decides that. |
| new | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| build | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| clean | R W D PERSON | no | Deletes files of the shared checkout; a person decides that. |
| stdio | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| examples | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| generate | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| scale-fixture | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| lint | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| format | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| schema | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| publish | R W REMOTE PERSON | no | Publishes outside the machine; a person decides that. |
| components | R W | no | Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target. |
| release | R W REMOTE PERSON | no | Releases for everyone; a person decides that. |
| benchmark | R W | no | Times this machine and writes a report; only meaningful on a machine no agent loads. |
| update | R REMOTE | update | plan only: `apply` is removed from the tool |
| auth whoami | R REMOTE | auth_whoami | asks the server who the machine is |
| auth status | R REMOTE | auth_status | asks the server for the sign-in state |
| autofix | R W D | autofix | rewrites source files; lists the affected files and refuses under another agent's claim; `--confirm` for more than one |
| statute list | R | statute_list | reads only |
| statute tree | R | statute_tree | reads only |
| checkpoint list | R | checkpoint_list | reads only |
| interaction list | R | interaction_list | reads only |
| interaction tree | R | interaction_tree | reads only |
| draft create | R W | draft_create | writes one draft |
| draft delete | R W D | draft_delete | deletes one draft |
| draft list | R | draft_list | reads only |
| definition list | R | definition_list | reads only |
| replica undo | R | replica_undo | `--dry-run` is bound: shows the plan only |
| replica restore | R | replica_restore | `--dry-run` is bound |
| replica quarantine | R | replica_quarantine | `--dry-run` is bound |
| replica intend | R W D PERSON | no | Approves a mass change on a person's behalf. |
| replica confirm | R W D REMOTE PERSON | no | Approves a mass change on a person's behalf. |
| replica status | R | replica_status | reads only |
| replica run | R W D REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica conflicts | R | replica_conflicts | `ack`, `show` and `out` are removed: nothing is acknowledged or written |
| replica snapshot | R W REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica compact | R W D REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica compaction | R REMOTE | replica_compaction | `--plan` is bound; reads the shared store |
| replica seed | R W REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica join | R W D REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica verify | R REMOTE | replica_verify | reads the shared store |
| replica relocate | R W D REMOTE PERSON | no | Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that. |
| replica self-check | R W | no | Starts trial daemons of the synchronisation. |
| completion | R | no | Prints a script for the shell of a person. |
| dashboard | R W D REMOTE PERSON | no | The control plane of people; agents never use it. |

## Build operations

| Command | Effects | Agents (tool) | Why not, or restriction |
| --- | --- | --- | --- |
| run | R W | run, plan_task, test_target | plan only: `--dry-run` is bound |
| run-record show | R | run_record_show |  |
| run-many | R W | run_many |  |
| affected | R W | affected |  |
| test-file | R W | test, test_file |  |
| test-rust | R W | test_rust |  |
| typecheck | R W | typecheck |  |
| land | R W D REMOTE | land | names the changeset files first; refuses a file changed since staging unless `--rebase` merges it |
| stage test | R W | stage_test |  |
| stage typecheck | R W | stage_typecheck |  |
| stage lock | R W | stage_lock |  |
| stage cargo | R W | stage_cargo |  |
| limits | R | limits |  |
| exec | R W D | exec | runs a command; refuses an unpublished `repo` command; the run record names the agent |
| watch | R W | no | Never ends by itself; an agent starts reruns with run. |
| graph | R | graph |  |
| show projects | R | show_projects |  |
| show project | R | show_project |  |
| show targets | R | show_targets |  |
| inputs | R | inputs |  |
| reset | R W D PERSON | no | Discards the graph and the local tool state; a human decision. |
| tools setup | R W REMOTE | tools_setup | downloads locked, hash-verified toolchains |
| tools verify | R | tools_verify |  |
| tools list | R | tools_list |  |
| tools exec | R W D | no | Runs any registered tool with arbitrary arguments; agents use the operation that owns the tool (run, cargo). |
| preflight | R | preflight |  |
| prelaunch | R W | prelaunch |  |
| incremental list | R | incremental_list |  |
| incremental plan | R | incremental_plan |  |
| incremental prepare | R W | incremental_prepare |  |
| incremental run | R W | incremental_run |  |
| incremental discard | R W D | incremental_discard |  |
| concurrency list | R | concurrency_list |  |
| concurrency plan | R | concurrency_plan |  |
| concurrency run | R W | concurrency_run |  |
| conformance list | R | conformance_list |  |
| conformance plan | R | conformance_plan |  |
| conformance run | R W | conformance_run |  |
| units plan | R | units_plan |  |
| units run | R W | units_run |  |
| units emit | R W | no | Writes build files into a directory of the caller's choice; part of the generated-target plumbing. |
| units exec | R W | no | The action of generated Nx targets and Bazel rules, not an operation of its own. |
| bench list | R | bench_list |  |
| bench run | R W | bench_run |  |
| bench compare | R | bench_compare |  |
| bench acceptance | R W | no | Runs every acceptance scenario of the course, print and the dashboard for many minutes and, with --in-place, edits tracked files of this checkout; a human or CI decision. |
| bench latency | R W | no | Times the developer commands on a fixed target and is only meaningful on a machine no other agent loads; a human or CI decision. |
| dependencies sync | R W REMOTE | dependencies_sync | downloads locked, hash-verified packages |
| dependencies lock | R W REMOTE | dependencies_lock | downloads; changes the lock file |
| dependencies ensure | R W REMOTE | dependencies_ensure | downloads locked, hash-verified packages |
| cargo check | R W | cargo_check |  |
| cargo build | R W | cargo_build |  |
| cache status | R | cache_status |  |
| cache gc | R W D PERSON | cache_gc_plan | plan only: `--dry-run` is bound |
| cache verify | R | cache_verify |  |
| cache dedupe | R W PERSON | no | Replaces files of the shared caches that other agents use by clones of one canonical file; a human decision. |
| cache cas | R W D PERSON | no | Cache adoption and collection operate on the machine store through the native cache commands. |
| cache clear | R W D PERSON | no | Empties the shared task cache that other agents use; a human decision. |
| remote-cache serve | R W REMOTE | no | Starts a long-running server, not an operation. |
| remote-cache status | R REMOTE | remote_cache_status |  |
| remote-cache gc | R W D REMOTE PERSON | no | Deletes shared remote cache content; a human decision. |
| remote-cache rotate | R W REMOTE PERSON | no | Rotates this machine’s fleet signing keys through the native administration command. |
| remote-cache evidence | R | remote_cache_evidence |  |
| capacity status | R | capacity_status |  |
| capacity run | R W D | capacity_run | as `exec`, under a capacity grant |
| leases status | R | leases_status |  |
| fleet status | R REMOTE | fleet_status |  |
| fleet hostname apply | R W PERSON | no | Renames this machine through sudo after a confirmation from the terminal; a human decision. |
| fleet broken sweep | R W | no | Sweeps the workspace and may keep sweeping until cancelled; the board is read with fleet status. |
| fleet schedule | R W REMOTE | no | Schedules fleet-wide background compilation, optionally continuously; the health record is read with fleet status. |
| fleet run | R W D REMOTE | fleet_run_* |  |
| fleet collect | R W D REMOTE | no | Deletes on other machines; a person decides that. |
| fleet mesh reach | R REMOTE | fleet_mesh |  |
| fleet mesh call | R W REMOTE | fleet_mesh | runs one gate verb on a peer |
| fleet mesh probe | R REMOTE | fleet_mesh |  |
| fleet why-not-ready | R | fleet_why_not_ready |  |
| scheduler status | R | scheduler_status |  |
| scheduler cancel | R W | scheduler_cancel |  |
| scheduler prioritize | R W | scheduler_prioritize |  |
| scheduler run | R W D | scheduler_run | as `exec`, through the queue |
| service host start | R W | no | Starts a resident service; consent to resident services is a person's. |
| service host status | R | service_host |  |
| service host stop | R W D | no | Stops the one graph service all agents of this machine share; a person decides that. |
| service host run | R W | no | Runs the resident service in the terminal of a person. |
| remote-execution serve | R W REMOTE | no | Starts a long-running cluster, not an operation. |
| remote-execution status | R REMOTE | remote_execution_status |  |
| remote-execution workers | R W REMOTE | no | Starts a long-running worker, not an operation. |
| remote-execution cancel | R W D REMOTE | no | The native administration command can cancel operations shared by the fleet, including all stuck operations. |
| doctor | R | doctor, doctor_repair |  |
| session open | R W | session_open |  |
| session status | R | session_status |  |
| session close | R W | session_close |  |
| session list | R | session_list |  |
| claim add | R W | claim_add |  |
| claim release | R W | claim_release |  |
| claim list | R | claim_list |  |
| claim who | R | claim_who |  |
| serve start | R W | no | Starts a long-running supervised server; the main session owns servers. |
| serve wait | R | no | Blocks until a supervised server is ready; not a bounded operation. |
| serve status | R | serve_status |  |
| serve list | R | serve_list |  |
| serve logs | R | serve_logs |  |
| serve stop | R W | no | Stops a supervised server another session may use; a human decision. |

## Not in the tree yet

| Command | Effects | Agents | Comes with |
| --- | --- | --- | --- |
| git status, diff, history, show, blame | R | git_* (without `page`) | developer-tools `wire.py` (turn 12) |
| terminal | R W PERSON | no: interactive program of a person | turn 12 |
| debug | R W PERSON | no: interactive program of a person | turn 12 |
| debugger list | R | debugger_list | turn 12 |
| debugger setup | R W REMOTE PERSON | no: installs host packages | turn 12 |
| fleet broken dependents | R | fleet_broken_dependents | the row and tool appear once the catalogue synopsis names the verb (turn 9) |
