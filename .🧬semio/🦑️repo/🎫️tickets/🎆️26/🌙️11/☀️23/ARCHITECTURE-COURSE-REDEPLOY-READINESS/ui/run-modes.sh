#!/bin/sh
# 🌗️ Walks the screens live against the proctor in every appearance mode — sh run-modes.sh
cd "$(dirname "$0")/../../../../../../../.." || exit 1
R=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui"
S=,quizzes,energy,ai,assignments,clips,board,badges,prefs,learner,physics
V3=390x844,820x1180,1440x900
SCREENS=$S TOP=15 node "$R/screens.mjs" all live
SCREENS=$S SCHEME=dark TOP=15 node "$R/screens.mjs" $V3 dark
SCREENS=$S FORCED=active TOP=15 node "$R/screens.mjs" $V3 forced
SCREENS=$S MOTION=reduce TOP=15 node "$R/screens.mjs" $V3 motion
SCREENS=$S LOCALE=en-US TOP=15 node "$R/screens.mjs" $V3 en
SCREENS=$S ZOOM=2 TOP=15 node "$R/screens.mjs" $V3 zoom
