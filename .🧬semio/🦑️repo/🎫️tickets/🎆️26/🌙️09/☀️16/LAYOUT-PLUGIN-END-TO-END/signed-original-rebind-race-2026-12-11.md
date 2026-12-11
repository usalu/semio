# Signed Original Poll Rebind Race

An old signed upload or read poll can wait while its mounted actor is rebound. If the old entry is canceled and a replacement opens before the old poll resumes, the stale poll previously called a current-entry cancellation and retired the replacement. Both caller owners now pass their exact observed entry to cancellation; whole-session abort still targets the current entry. The old upload regression reproduced the failure in 20261210T235742864Z-63219-z0s2s0.

The actual signed caller and Store worker integration passed nine upload cases in 20261210T235914437Z-67520-hifpc6 and five read cases in 20261210T235914437Z-67519-8auyoi, including replacement during an old pending poll. Their shared neutral receipt values matched SQLite in 20261210T235914437Z-67521-6v5cvk. Store/Hub wire and session boundaries were mocked; no mounted browser or real Hub journey was run.
