# Shell command journal stale admission

Panel and tab operations occur in shell state and separately issue `noteShellCommand` to record a shell history entry, including an inverse when supplied. The observed refusal therefore concerns the journal action, not proof the panel action failed. Suppressing it would lose the entry.

The framework's `CommitPolicy::for_verb` already declares `noteShellCommand` and other live-root history operations `RebaseOnLive`; the later reserved commit validator honors that policy and still checks cancellation and route refusal. The earlier completed-job admission had an unconditional revision comparison, refusing those same verbs before they could reach the live-root validator. It now applies that comparison to strict verbs only. The pending job is held in its app instance's `pending_reserved` map; the change does not move it to another document or bypass the later permit checks.

The existing mounted regression `note_shell_command_commits_after_a_document_edit_landed_between_its_admission_and_its_commit` explicitly admits a note, commits a document edit before settling it, and requires one journal entry. It covers the reported race. A remote-only `repo test-file` request was cancelled while waiting for capacity; neither a pre-change red run nor a post-change green run was obtained. No browser or heavy local test was started.
