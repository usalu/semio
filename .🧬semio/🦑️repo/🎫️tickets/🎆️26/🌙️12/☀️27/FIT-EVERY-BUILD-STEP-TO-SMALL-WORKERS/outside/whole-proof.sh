#!/bin/zsh
# 🧾️ The whole proof of the two stages, one after the other: stage text into the copy turn-9, half states (loading, then whole commands with the full list), both tests with both lists, the other affected tests. Usage, from the checkout root: outside/whole-proof.sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
python3 -I "$T/outside/program-text.py" stage || exit 8
echo "#### half states, loading"; python3 -I "$T/outside/half-states.py" 20
echo "#### half states, whole commands with the full list"; python3 -I "$T/outside/half-commands.py"
echo "#### both lists"; "$T/outside/both-lists.sh"
echo "#### the other affected tests"; python3 -I "$T/outside/rest-of-the-tests.py"
echo "#### END"; date
