#!/usr/bin/env bash
cd "$(dirname "$0")"
LABEL=t5 TRACE=1 bash as-test.sh 🧊️3d command_cost
LABEL=t5b TRACE=1 bash as-test.sh ◻️2d command_cost
