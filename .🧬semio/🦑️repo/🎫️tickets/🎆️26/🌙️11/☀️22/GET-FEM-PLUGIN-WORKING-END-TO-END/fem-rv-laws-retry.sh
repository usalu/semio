T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/rv"
until grep -aq '^rc=' "$G/laws-2d-panels3.log" 2>/dev/null; do sleep 10; done
until grep -rqE "(struct|type|enum) EigenCaptionTerms" /c/semio/✏️s/🔌️plugins/🏗️fem/⚙️engine 2>/dev/null; do sleep 30; done
run() { RV_NOCAP= RV_LOG="$G/$1.log" PKG_OVERRIDE="$2" bash "$T/fem-rv-run.sh" test "$3" "$4" "$5"; }
run laws-3d-loop semio-s-artifact-fem-3d-editor 3d "--test editor_app_2" a_loop_or_waveform
run laws-3d-panels2 semio-s-artifact-fem-3d-editor-panels 3d "--lib" results_panel_number_rows
run laws-2d-space semio-s-artifact-fem-2d-editor 2d "--test editor_app" the_space_chord_fires_playback
run laws-2d-panels3 semio-s-artifact-fem-2d-editor-panels 2d "--lib" results_panel_number_rows
