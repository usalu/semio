//! 🧭️ Rust side of the journeys case: every interactive scenario is a person's session with the real `semio` binary inside a pseudo-terminal, driven by the journey driver crate (portable-pty as the terminal, vt100 as the screen model), so the handlers throw when what a person would read deviates from the committed vectors.
//! The subject half is gated behind the `sut` feature so the oracle role never links the driver.
//!
//! @see ./🥒️.feature
//! @see ../../🤖️journey-driver/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    pub use semio_dashboard_journey_driver::{load, workspace};
    pub use semio_dashboard_journey_driver_journeys as journeys;
    use semio_repo_test_host::{Json, Outcome};

    /// 🏁️ Runs one session to its end; a deviation panics and the host reports it as a failure.
    pub fn held(session: fn()) -> Result<Outcome, String> {
        session();
        Ok(Outcome::projection(Json::Object(vec![("held".to_string(), Json::Bool(true))])))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = {
        use subject::{journeys, load, workspace};
    let adapter = adapter.subject("actual-rust-journey-fixture-source-resolves-the-shared-authored-script", |_| subject::held(workspace::assert_fixture_source));
    let adapter = adapter.subject("actual-rust-journey-binary-selection-requires-the-owner-supplied-executable", |_| subject::held(workspace::assert_binary_selection));
    let adapter = adapter.subject("a-selected-overview-task-can-be-stopped-in-both-languages", |_| subject::held(journeys::a_selected_overview_task_can_be_stopped_in_both_languages));
    #[cfg(unix)]
    let adapter = adapter.subject("a-selected-overview-task-can-be-stopped-during-disconnection", |_| subject::held(journeys::a_selected_overview_task_can_be_stopped_during_disconnection));
    #[cfg(unix)]
    let adapter = adapter.subject("a-launch-stranded-before-the-daemon-reaches-the-same-task-after-reconnect", |_| subject::held(journeys::a_launch_stranded_before_the_daemon_reaches_the_same_task_after_reconnect));
    let adapter = adapter.subject("the-fleet-shows-live-detail-and-store-loss-in-both-languages", |_| subject::held(journeys::the_fleet_shows_live_detail_and_store_loss_in_both_languages));
    let adapter = adapter.subject("a-failed-check-restarts-from-its-selected-tasks-row", |_| subject::held(journeys::a_failed_task_can_be_restarted_with_its_visible_overview_shortcut));
    let adapter = adapter.subject("a-second-dashboard-stops-only-the-selected-task-group", |_| subject::held(journeys::a_second_dashboard_can_stop_only_the_selected_task_group));
    let adapter = adapter.subject("a-custom-filter-selects-the-right-task-and-fleet-origin-in-both-languages", |_| subject::held(journeys::a_custom_filter_selects_the_right_task_and_fleet_origin_in_both_languages));
    let adapter = adapter.subject("a-draft-starts-and-is-discarded-after-visible-confirmation", |_| subject::held(journeys::a_draft_starts_and_is_discarded_after_visible_confirmation));
    let adapter = adapter.subject("a-closed-ticket-reopens-with-the-required-durable-human-prompt", |_| subject::held(journeys::a_closed_ticket_reopens_with_the_required_durable_human_prompt));
    let adapter = adapter.subject("two-dashboard-users-can-create-a-first-ticket-without-overwriting-each-other", |_| subject::held(journeys::two_dashboard_clients_open_the_first_ticket_without_overwriting));
    let adapter = adapter.subject("a-new-ticket-backed-task-appears-in-a-running-dashboard", |_| subject::held(journeys::a_new_ticket_task_becomes_launchable_in_the_running_dashboard));
    #[cfg(windows)]
    let adapter = adapter.subject("the-terminal-driver-reports-physical-emoji-widths", |_| subject::held(journeys::the_terminal_driver_reports_physical_emoji_widths));
    let adapter = adapter.subject("a-workspace-terminal-streams-shell-input-and-exits-inside-the-dashboard", |_| subject::held(journeys::a_workspace_terminal_streams_shell_input_and_exits_inside_the_dashboard));
    let adapter = adapter.subject("tabs-occupy-every-corner-and-own-fullscreen-and-close-controls", |_| subject::held(journeys::tabs_occupy_every_corner_and_own_fullscreen_and_close_controls));
    let adapter = adapter.subject("launcher-text-editing-follows-the-visible-hardware-cursor", |_| subject::held(journeys::launcher_text_editing_follows_the_visible_hardware_cursor));
    let adapter = adapter.subject("a-task-is-started-from-the-launcher-receives-typed-words-and-shows-its-exit", |_| subject::held(journeys::a_task_is_started_from_the_launcher_receives_typed_words_and_shows_its_exit));
    let adapter = adapter.subject("a-finished-task-shows-its-exit-code", |_| subject::held(journeys::a_finished_task_shows_its_exit_code));
    let adapter = adapter.subject("resizing-the-terminal-reflows-the-view-and-informs-the-task", |_| subject::held(journeys::resizing_the_terminal_reflows_the_view_and_informs_the_task));
    let adapter = adapter.subject("detaching-leaves-the-task-running-and-attaching-restores-its-output", |_| subject::held(journeys::detaching_leaves_the_task_running_and_attaching_restores_its_output));
    let adapter = adapter.subject("a-reattached-view-replays-a-gapless-run-of-the-task-output", |_| subject::held(journeys::a_reattached_view_replays_a_gapless_run_of_the_task_output));
    let adapter = adapter.subject("two-views-of-one-workspace-show-the-same-tasks", |_| subject::held(journeys::two_views_of_one_workspace_show_the_same_tasks));
    let adapter = adapter.subject("the-incremental-screen-equals-a-full-repaint", |_| subject::held(journeys::the_incremental_screen_equals_a_full_repaint));
    let adapter = adapter.subject("a-task-started-from-the-dashboard-is-listed-by-the-command-line", |_| subject::held(journeys::a_task_started_from_the_dashboard_is_listed_by_the_command_line));
    let adapter = adapter.subject("the-terminal-driver-preserves-committed-unicode-text", |_| subject::held(journeys::the_terminal_driver_preserves_committed_unicode_text));
    let adapter = adapter.subject("a-configured-command-starts-with-one-click", |_| subject::held(journeys::a_configured_command_starts_with_one_click));
    let adapter = adapter.subject("rendered-form-text-remains-inside-its-window", |_| subject::held(journeys::rendered_form_text_remains_inside_its_window));
    let adapter = adapter.subject("a-control-space-prefix-arms-the-next-key", |_| subject::held(journeys::a_control_space_prefix_arms_the_next_key));
    let adapter = adapter.subject("hover-and-selection-are-visible-and-select-the-clicked-command", |_| subject::held(journeys::hover_and_selection_are_visible_and_select_the_clicked_command));
    let adapter = adapter.subject("the-launcher-uses-all-available-window-space", |_| subject::held(journeys::the_launcher_uses_all_available_window_space));
    let adapter = adapter.subject("tabs-dock-with-a-preview-and-escape-cancels-the-drag", |_| subject::held(journeys::tabs_dock_with_a_preview_and_escape_cancels_the_drag));
    let adapter = adapter.subject("a-live-server-moves-between-split-axes-and-tabs-without-restarting", |_| subject::held(journeys::a_live_server_moves_between_split_axes_and_tabs_without_restarting));
    let adapter = adapter.subject("a-localized-form-submits-choices-flags-quoted-arguments-and-environment", |_| subject::held(journeys::a_localized_form_submits_choices_flags_quoted_arguments_and_environment));
    let adapter = adapter.subject("settings-changes-persist-when-the-view-is-reopened", |_| subject::held(journeys::settings_changes_persist_when_the_view_is_reopened));
    let adapter = adapter.subject("a-ready-server-opens-its-address-restarts-and-stops-from-the-view", |_| subject::held(journeys::a_ready_server_opens_its_address_restarts_and_stops_from_the_view));
    let adapter = adapter.subject("a-read-only-repository-action-runs-from-the-launcher", |_| subject::held(journeys::a_read_only_repository_action_runs_from_the_launcher));
    let adapter = adapter.subject("native-files-browse-edit-unicode-save-reopen-conflict-and-discard-without-an-external-editor", |_| subject::held(journeys::native_files_browse_edit_unicode_save_reopen_conflict_and_discard_without_an_external_editor));
    let adapter = adapter.subject("german-native-files-use-customized-controls-and-retain-unsaved-changes-on-close", |_| subject::held(journeys::german_native_files_use_customized_controls_and_retain_unsaved_changes_on_close));
    let adapter = adapter.subject("an-unresolved-language-has-no-preselection-and-cancels-without-a-preference-event", |_| subject::held(journeys::an_unresolved_language_has_no_preselection_and_cancels_without_a_preference_event));
    let adapter = adapter.subject("an-explicit-language-choice-reopens-from-its-durable-event", |_| subject::held(journeys::an_explicit_language_choice_reopens_from_its_durable_event));
    let adapter = adapter.subject("a-task-speaks-the-language-the-command-line-speaks", |_| subject::held(journeys::a_task_speaks_the_language_the_command_line_speaks));
    let adapter = adapter.subject("a-task-speaks-the-language-the-dashboard-speaks", |_| subject::held(journeys::a_task_speaks_the_language_the_dashboard_speaks));
    let adapter = adapter.subject("a-cancelled-task-replays-its-exact-terminal-receipt-after-reattaching", |_| subject::held(journeys::a_cancelled_task_replays_its_exact_terminal_receipt_after_reattaching));
    let adapter = adapter.subject("maximum-native-document-stays-responsive", |_| subject::held(journeys::maximum_native_document_stays_responsive));
    let adapter = adapter.subject("open-one-archived-task-without-replaying-the-other-retained-outputs", |_| subject::held(journeys::a_full_retained_history_reopens_and_filters_from_the_keyboard));
    let adapter = adapter.subject("launch-or-preview-one-repository-test-file-from-the-keyboard", |_| subject::held(journeys::a_person_can_launch_an_exact_repository_test_file_from_the_keyboard));
    let adapter = adapter.subject("preview-a-native-test-through-the-repository-gate", |_| subject::held(journeys::a_person_can_preview_a_file_through_the_actual_native_repo_gate));
    let adapter = adapter.subject("an-agent-test-is-visible-read-only-after-dashboard-reattachment", |_| subject::held(journeys::an_agent_test_is_visible_read_only_after_dashboard_reattachment));
    let adapter = adapter.subject("the-selected-fleet-worker-is-prefilled-and-receives-the-exact-test-path", |_| subject::held(journeys::the_selected_fleet_worker_is_prefilled_and_receives_the_exact_test_path));
    let adapter = adapter.subject("concurrent-tests-on-different-workers-are-distinguishable-in-tasks", |_| subject::held(journeys::concurrent_tests_on_different_workers_are_distinguishable_in_tasks));
    let adapter = adapter.subject("require-a-fleet-worker-and-cancel-the-exact-supervised-file-test", |_| subject::held(journeys::a_person_can_launch_monitor_and_cancel_one_fleet_test_from_the_keyboard));
    let adapter = adapter.subject("sixteen-views-attach-to-one-workspace-and-see-the-same-output", |_| subject::held(load::sixteen_views_attach_to_one_workspace_and_see_the_same_output));
    let adapter = adapter.subject("typing-in-the-launcher-over-fifty-thousand-commands-repaints-within-the-latency-budget", |_| subject::held(load::typing_in_the_launcher_over_fifty_thousand_commands_repaints_within_the_latency_budget));
    let adapter = adapter.subject("a-view-stays-connected-while-a-task-prints-ten-megabytes", |_| subject::held(load::a_view_stays_connected_while_a_task_prints_ten_megabytes));
    let adapter = adapter.subject("launcher-command-previews-stay-responsive-with-a-retained-build-graph", |_| subject::held(load::launcher_command_previews_stay_responsive_with_a_retained_build_graph));
    let adapter = adapter.subject("navigation-and-launch-stay-responsive-beside-a-large-retained-fleet", |_| subject::held(load::navigation_and_launch_stay_responsive_beside_a_large_retained_fleet));
    let adapter = adapter.subject("cold-preference-journals-keep-the-first-frame-cancellable", |_| subject::held(load::cold_preference_journals_keep_the_first_frame_cancellable));
    let adapter = adapter.subject("a-warm-launcher-stays-responsive-after-a-large-inventory-and-can-start-and-stop-a-task", |_| subject::held(load::a_warm_launcher_stays_responsive_after_a_large_inventory_and_can_start_and_stop_a_task));
    let adapter = adapter.subject("noisy-task-output-keeps-keyboard-navigation-and-stop-responsive", |_| subject::held(journeys::noisy_task_output_keeps_keyboard_navigation_and_stop_responsive));
    let adapter = adapter.subject("fleet-detail-tracks-readiness-failures-and-live-stage-outcomes", |_| subject::held(journeys::fleet_detail_tracks_readiness_failures_and_live_stage_outcomes));
    let adapter = adapter.subject("the-fixture-resize-task-reports-a-plain-pseudo-terminal-resize", |_| subject::held(journeys::fixture_resize_task_reports_a_plain_pseudo_terminal_resize));
    let adapter = adapter.subject("guided-files-create-rename-confirm-retained-removal-and-cancel-folder-commands", |_| subject::held(journeys::guided_files_create_rename_confirm_retained_removal_and_cancel_folder_commands));
    let adapter = adapter.subject("non-empty-directory-commands-browse-authenticated-retained-descendants-read-only", |_| subject::held(journeys::nonempty_directory_commands_browse_authenticated_retained_descendants_read_only));
    let adapter = adapter.subject("the-host-time-scale-follows-the-shared-vectors", |_| subject::held(journeys::the_host_time_scale_follows_the_shared_vectors));
        adapter
    };
    adapter
}
