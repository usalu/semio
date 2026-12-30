# Preserve rename while busy

Submitting an in-progress rename while a slow save was running closed the editor and discarded its value: the operation guard silently refused the rename after the UI had already cleared it. The mounted regression reproduced the missing textbox before the fix.

Row actions and their keyboard shortcuts are now unavailable while another library operation runs. The rename form retains its value and rejects submission until the operation finishes, including implicit form submission; afterward the user can apply the name. The existing operation Cancel remains available.

A language-neutral fixture supplies the name, and SQLite independently verifies the final committed name. The complete mounted library suite passed 35/35; after adding keyboard assertions, the focused regression passed 1/1.
