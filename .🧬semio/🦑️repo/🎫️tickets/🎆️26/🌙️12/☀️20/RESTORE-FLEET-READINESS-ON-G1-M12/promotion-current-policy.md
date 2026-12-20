# Current Promotion Policy

The current sealed trampoline classifies `repo run repo-mcp:install` as a current command and passes `current: true` to promotion. Its bounded-wait policy can return `busy` after the shared command deadline. If no promotion was accepted, an install whose source requests green adoption can continue with an adopted generation; an incompatible green generation can then fail the stage.

The existing trampoline test named `a current command promotes with the wait demand and refuses (exit 75) when no promotion succeeded` explicitly expects a busy result to end with exit 75 for a generic `repo-mcp:install`. A repair for the worker readiness case needs to distinguish the automatic readiness installation from an interactive current command, wait and retry a genuinely busy promotion with progress and cancellation, and preserve the bounded refusal for other callers. The existing tests also exercise cancellation and inherited pins. No change has yet been made to this policy and no end-to-end fix is established.

At the later observation the worker had started repo-mcp again; `why-not-ready` still displayed the earlier missing-export failure while the stage was working. Dry-run collection request `11aea1380e95` remained requested.
