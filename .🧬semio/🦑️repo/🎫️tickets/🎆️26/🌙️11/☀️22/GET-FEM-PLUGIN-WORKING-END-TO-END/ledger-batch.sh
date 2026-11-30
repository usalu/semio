#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; R="bash $T/ledger-run.sh"
F=/c/semio/🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/📦️packages/🦀️rust
$R ledger "$F" semio-framework-job-payload --test original-page-transfer
$R solve2d 2d semio-s-artifact-fem-2d-editor --test editor_app_2 -- results_settle::a_settled_first_solve_closes_cleanly_2d
$R edit2d 2d semio-s-artifact-fem-2d-editor --test editor_app_2 -- results_settle::edit_undo_redo_add_region_sequence_settles_2d
