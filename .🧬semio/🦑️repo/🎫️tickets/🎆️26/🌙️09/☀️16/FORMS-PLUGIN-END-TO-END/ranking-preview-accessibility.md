# Ranking preview accessibility

The current forms blueprint already projects ranking as a distinct block-list preview and the renderer draws numbered rows. The prior release report describes older installed bytes. The preview was hidden from assistive technology.

The block-list renderer now exposes the ranking as a semantic ordered list, and references it from the card button's accessible description. It remains non-interactive; the respondent control is unchanged. The renderer test reads language-neutral JSON cases and uses Testing Library's independent role queries to check ordered items, overflow and the association with the card. The existing display limit is preserved.

Validation: the focused `repo test-file` request waited behind the host capacity gate without starting and was cancelled; it has not produced a result. The host refused even a dry-run admission at the time of writing. No release or Pages publication was performed.
