#!/bin/sh
# 🔗️ One serial chain after request o2: store returned-read laws, store-engine lib, the four write laws, the selection laws; MEM=2000 each, one capacity request at a time.
cd "$(dirname "$0")" || exit 1
while kill -0 24418 2>/dev/null; do sleep 15; done
export MEM=2000
W="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
python3 native-one-2026-11-28.py s1 . test --no-fail-fast -p semio-os-store-tests-02 -- retained_member_common_root_copies_history_under_grant_and_publishes_three_lanes_once store_close_waits_for_a_live_snapshot_read_then_retires_its_returned_owner returned_snapshot_read_releases_an_alias_before_the_displaced_root_and_retires_a_unique_fallback store_close_releases_a_returned_read_before_its_displaced_root --nocapture --test-threads=1
python3 native-one-2026-11-28.py s2 . test --no-fail-fast -p semio-os-store-engine --lib
python3 native-one-2026-11-28.py w3 "$W" test --no-fail-fast -p semio-s-artifact-draw-drawing-write -- drawing_owned_serializer_original_routes drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes drawing_compressed_png_original_funding original_export_blocked_font_reservation_returns_to_the_same_caller --nocapture --test-threads=1
python3 native-one-2026-11-28.py t9 . test --no-fail-fast -p semio-plugin-tests-09-2 -- delete_then_hover_then_undo delete_then_user_clear_then_undo undo_then_clear_then_an_unrelated_edit redo_then_undo_restores a_commands_own_clear_write_keeps_the_pruned_selection a_pruned_selection_is_restored
