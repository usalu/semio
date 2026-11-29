#!/bin/bash
# Runs the WP3 native laws one after another (one build at a time): nudge relative-leaf law, trace law, concurrent nudge law.
set -u
T="$(cd "$(dirname "$0")" && pwd)/🗑️generated"; mkdir -p "$T"
cd "$(cd "$(dirname "$0")" && git rev-parse --show-toplevel)/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
run() { repo capacity run --memory=3000 --cpu=2 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p "$1" --lib "$2" > "$T/wp3-$3.txt" 2>&1; }
run semio-s-artifact-draw-drawing-editor-commands-tests eight_back_to_back n4
run semio-s-artifact-draw-drawing-editor-tool finished_trace t2
run semio-s-artifact-draw-drawing-editor-commands-tests the_file_request_arguments i1
grep -hE "^test .*(ok|FAILED)$|^test result|^error(\[|:)|exceeds its source|panicked" "$T"/wp3-n4.txt "$T"/wp3-t2.txt "$T"/wp3-i1.txt
