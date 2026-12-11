#!/usr/bin/env bash
cd "$(dirname "$0")"
LABEL=vp ./rl-fw.sh semio-framework-value-persistent --lib
LABEL=ret ./rl-fw.sh semio-framework-value-retirement
LABEL=final3d ./rl-ed.sh 🧊️3d command_cost
LABEL=final2d ./rl-ed.sh ◻️2d command_cost
echo alldone > 🗑️generated/rl/final.done
