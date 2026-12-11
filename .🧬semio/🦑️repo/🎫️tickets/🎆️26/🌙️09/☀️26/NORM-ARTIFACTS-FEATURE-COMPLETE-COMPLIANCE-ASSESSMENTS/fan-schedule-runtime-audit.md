# DIN 18599 Fan Schedule and Build Audit

## Fan Schedule

The choice metadata offers three named schedules and a generic choice. The shared properties inspector renders the nullable value as a choice and the DIN edit resolver translates `generic` to null before resolving `change-zone-fan-schedule`; the mutation diff distinguishes explicit clear from no change and inverse restores the previous value. The editor behavior test exercises selection, weighted balance change, and clearing. A null value displays as empty rather than the label “Generic zone estimate”; this is a presentation inconsistency, not a missing mutation hook. The test dispatches commands, so it does not prove a rendered host interaction.

The check reports only explicitly selected schedules, marks mismatches unverified, and the energy checks flag mismatches. Applicable office and school schedules use 3,250 and 1,800 hours per year respectively; otherwise the balance uses the generic zone estimate. The fan electrical energy uses the volume-weighted zone annual hours. Source inspection found no other direct runtime consumers of the field besides this check and calculation; snapshot serialization and SQLite projection include it. This is a source audit, not proof of normative adequacy or a successful build.

## Existing Build and Play Evidence

At inspection, the shared process table showed the admitted `repo run-many` build for norm-din4108, norm-din4108-rs and repo-mcp still running after approximately one hour (wrapper PID 64581, command PID 64582); no completion result was observed. DIN 18599 repo test-file and test-rust invocations were present in sleeping state, including the fan mutation test. Several older repo invocations were also sleeping. No active Playwright process or completed Play result was visible in the inspected process table. A sleeping process alone does not establish a failure or successful test. No build or Play run was started by this audit.
