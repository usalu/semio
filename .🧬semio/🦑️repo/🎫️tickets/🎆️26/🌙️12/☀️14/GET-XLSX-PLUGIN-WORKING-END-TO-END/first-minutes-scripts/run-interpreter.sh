#!/bin/zsh
# Runs the interpreter suite of the rebased tree without the tree-window laws, whose fixture that tree does not hold yet.
W=/Users/ueli/.l/3f08/xlsx-work
python3 $W/first-minutes/skip.py skip
trap "python3 $W/first-minutes/skip.py restore" EXIT
zsh $W/bin/ts.sh zsh $W/first-screen-tc/vt.sh '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react' 'Interpreter/🟦️.tsx' > $W/logs/first-minutes-interpreter.txt 2>&1
echo exit $?
