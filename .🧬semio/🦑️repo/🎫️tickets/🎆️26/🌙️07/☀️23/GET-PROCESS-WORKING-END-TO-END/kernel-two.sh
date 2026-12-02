#!/bin/zsh
# 🧊️ Scoped-validation check: boolean unit-tests then engine operation_jobs units, one capacity grant.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
$T/kernel-one.sh k4-unit.txt test -j 1 --no-fail-fast -p semio-framework-3d-brep-boolean-unit-tests -- --nocapture
$T/kernel-one.sh k4-engine.txt test -j 1 --no-fail-fast -p semio-framework-3d-brep-engine-tests job_driven_one_unit -- --nocapture --test-threads=1
