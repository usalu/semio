#!/bin/zsh
cd /Users/niloufarghandehariyoon/Developer/semio
export PATH="$HOME/.local/share/semio/launcher/bin:$PATH" SEMIO_TEACHING_PROFILE=preview SEMIO_TEACHING_LANGUAGE=de PYTHONPATH=$PWD
for c in "$@"; do echo "##### $c"; .🧬semio/🎓️teaching/⚡️cache/python/bin/python "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🔊️speech/🎚️pacing/🐍️.py" "$c/🐍️.py" 2>&1; echo "exit $?"; done
