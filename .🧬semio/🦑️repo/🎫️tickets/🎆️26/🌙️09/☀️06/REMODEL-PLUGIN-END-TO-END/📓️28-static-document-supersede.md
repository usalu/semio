# Static document replacement prompt

The shell had an active replacement gate but no mounted question. An import that
identified an at-risk document waited on an unanswered promise. ShellHost now
mounts the gate in the existing shell-scoped Dialog, with localized alertdialog
name, Cancel as the initial focus, Escape cancellation and focus restoration.
The canonical browser library sets risk from its unsaved/unavailable/lost-writer
state, so an already saved document does not prompt merely because it has history.

Five current DOM tests passed including English Cancel and Save, German Continue,
Escape, and removal of the shell while an asynchronous risk read is pending.
The latter failed before cancellation reached the active request. The browser
quota journey now requests a real Import Document and Cancel answer but awaits
the authored candidate.
