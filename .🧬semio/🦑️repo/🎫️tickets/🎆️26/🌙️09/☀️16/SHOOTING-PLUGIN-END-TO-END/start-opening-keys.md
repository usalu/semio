# A key pressed while the document opens was lost

Cause: the document cover takes every key of its shell (`useEditorCoverV1`) and passed only tool and utility choices on.
`mod+p` was swallowed without a word, typing into an opened palette was swallowed and Escape there cancelled the
opening, and `mod+i` was answered with "still opening".

Now: chrome shortcuts (`chromeShortcuts`) act at once; keys given outside the covered editor go their way; commands of the
kind `shell` (import, export, copy) are held for their program and run once when the opening ends, in the order given,
unless the press no longer counts for a file dialog, which is said; editing commands stay refused in words.

The opening ends 0.5 to 0.6 s after the drawing shows (hardware GPU): the guest confirming the first camera (`setCamera`
and its settle turns). Not changed. Probes: `opening-probe.mjs`, `opening-keys.mjs`.
