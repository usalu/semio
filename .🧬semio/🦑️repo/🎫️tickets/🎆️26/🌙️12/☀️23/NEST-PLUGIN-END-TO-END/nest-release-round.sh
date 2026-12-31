#!/bin/sh
# 🔁️ The former build-copy release round is retired; see the ticket audit for current-source release gates.
printf "%s\n" "Release round disabled: the build-copy pipeline cannot establish current-source provenance." "See release-output-audit-1228.md in this ticket for guarded official commands." >&2
exit 1
