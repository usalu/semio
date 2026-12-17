# Current Fleet Eligibility

The current read-only native readiness query reported 21 registered workers: zero ready, 12 retired, two without readiness records, and seven in setup. Five setup workers are at native stage 1/5; two are at repo-mcp stage 2/5. Five of the seven report only a generic repository command failure. One native-stage worker reports pinned Node provisioning failure; another reports that an owned bootstrap executable is required. The report does not establish a more specific cause for the generic failures.

The next action is to resolve the two specific prerequisites through their normal owners and obtain fresh structured failure evidence for the generic cases before attributing them to storage or changing worker state. Retired status requires the operator; no worker action was performed in this audit.
