# ✂️ Split of `semio-framework-repo-dashboard-terminal-core`

Measured with the gate's own counter (`readRustSourceClosureV1`, active lines, entry `🧱️core/🦀️.rs`, host cfg `unix` + macos). Post-turn-11 = the terminal folder with `turn11.patch` and `repair-11.patch` applied in a scratch copy. Nothing was compiled.

| state | host | with cfg `test` |
| --- | --- | --- |
| live | 3,827 | 4,090 |
| after turn 11 | **4,210** (limit 4,000) | 4,473 |

**Turn 11 therefore breaks the boundary** (`🧭️views` joins the core, 251 lines). The split belongs to turn 11.

## Why this is no pure move

The modules call each other in both directions through `impl Dashboard` blocks (about 2,500 lines). Inherent methods must stay in the crate of `Dashboard`, so whatever moves up becomes a method of an extension trait and its callers need a `use`.

## Plan

New crate `semio-framework-repo-dashboard-terminal-flow` (`🖥️terminal/🌊️flow/`), above the core: everything that only the composition and the tests call, namely the daemon receive loop, the polling and the input handling. The set below is closed upwards: no method that stays in the core calls a method that moves.

| crate | active lines (estimate) | share of 4,000 |
| --- | --- | --- |
| terminal-core | about 2,840 | 71 % |
| terminal-flow | about 1,370 plus its `use` lines and trait declarations (about 1,600) | 40 % |

Steps:

1. In the new crate, one trait per source module (`SessionFlow`, `FleetFlow`, `PlaneFlow`, `ViewFlow`, `SourceFlow`, `WindowFlow`), each implemented for `Dashboard`, in `🌊️flow/<area>/🦀️.rs`.
2. Move the methods listed below; `Dashboard::new` stays.
3. In the core make these 14 methods `pub`: `body_title`, `commit_launch`, `fleet_status_revision`, `fleet_view`, `plane_slot_state`, `preflight`, `ready_url_for`, `refresh_session_views`, `retry_hidden_replays`, `select_refusal`, `send_replay_subscription`, `stage_session`, `unsubscribe_hidden_replay`, `worker_test_wait_notice`; also the fields `agent_jobs_age_check`, `run_lookups`, `launcher_projection` and every other `pub(super)`/`pub(crate)` item the compiler then names (text analysis only).
4. `🖥️terminal/🦀️.rs`, `⌨️controls` and the terminal unit tests import the traits (one `pub use` of a prelude in the composition crate keeps this to one line per file).
5. Dependencies of the new crate: terminal-core, terminal-work, blockers-view, terminal-work-read, fleet-view, `dashboard_{cli,feedback,fleet,inventory,labels,launch,preferences,registry,source_view,wire}`, `semio-framework-filesystem-workspace`, `semio-ui-tui-{core,engine,frame,terminal,vt,widgets}`, `ui_locale`, `ui_styling`. Which of these the core can then drop is for the compiler's unused-dependency report.
6. Gate: measure both crates again (each at most 3,000), then `test` for terminal-core, terminal-flow and terminal.

## Methods that move

**fleet** (136 lines): `apply_fleet`, `apply_fleet_status`, `cancel_waiting_worker_test`, `fleet_input`, `fleet_request`, `pending_worker_selection`, `resume_worker_test`, `selected_worker`, `sync_fleet`, `test_on_worker`, `worker_test_can_cancel`

**panes** (9 lines): `edit_filter`

**plane** (137 lines): `feed_agents`, `feed_claims`, `feed_work`, `plane_activate`, `plane_command`, `plane_input`, `plane_selected_goal`, `plane_selected_ticket`, `plane_show_filtered`, `plane_wanted`, `poll_plane`, `poll_run_lookups`, `sync_plane`

**sessions** (780 lines): `adopt_preference`, `apply`, `attach_open_sessions`, `begin_attach_sessions`, `begin_authoritative_session_roster`, `begin_open_ready`, `begin_shutdown`, `can_send_stop_run`, `cancel_inventory`, `cancel_open_ready`, `cancel_pending_start`, `clear_daemon_link`, `clear_observed_readiness`, `control_session`, `discover_inventory`, `expire_task_action_receipts`, `feed_output`, `finish_unconfirmed_start`, `flush_launch_stops`, `flush_replay_subscriptions`, `flush_starts`, `flush_stops`, `focus_newest_session`, `interrupt_unseen_sessions`, `observe_session_change`, `observe_start`, `observe_stop`, `opening_notice`, `poll_background`, `poll_daemon`, `poll_preflight`, `ready_address`, `record_task_action_failure`, `refresh_inventory`, `replay_received_bytes`, `request_open_ready`, `reset_terminal`, `restore_sessions`, `selected_active_group`, `selected_run_id`, `selected_session_id`, `selected_start_status`, `selected_stop_status`, `send_input`, `set_catalogue`, `set_registry`, `settle_start`, `show_hidden_sessions`, `start`, `stop_selected_group`, `tick_agent_jobs`, `update_agent_jobs_age`

**sources** (59 lines): `activate_file`, `apply_local_source_effects`, `begin_history`, `begin_management`, `cancel_source`, `discard_document`, `files_key`, `flush_source_effects`, `inspect_recovery`, `management_blocks_edit`, `management_paste`, `next_history_page`, `open_files`, `paint_files`, `poll_documents`, `refresh_documents`, `reload_document`, `request_source`, `save_document`, `with_sources`

**views** (110 lines): `activate_blocker_row`, `feed_blockers`, `feed_glance`, `feed_runs`, `follows_log`, `poll_glance`, `poll_views`, `start_glance`, `view_back`

**windows** (143 lines): `activate_launcher_item`, `apply_capabilities`, `carry_out`, `click_launcher`, `cycle_window`, `focus_title`, `focused`, `follow_stage`, `launcher_input`, `paint_launcher`, `report_keymap_problems`, `running`, `set_appearance`, `status_of`, `sync_chrome`, `sync_launchers`, `sync_sizes`, `terminal_has_keyboard`, `terminal_node`, `window_order`, `with_launcher`, `with_window`

## Written

`outcome-packages/turns/split-terminal-flow.patch`, after `turn11.patch`, `repair-11.patch` and `red-tests/dashboard-cli-scenario.patch`. It differs from the estimate above: 105 methods move instead of 128 (the polling of the fleet, plane and view windows stays, so that their readers and slots stay private), the sources module moves whole, and each area with internal steps has a second, crate-private trait. Measured after applying: terminal-core 2,656 active lines (2,920 with cfg `test`), terminal-flow 1,897 (1,919). Nothing is compiled.
