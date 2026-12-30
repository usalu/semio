# 🕳️ Proposal for the next version: a send that is never answered leaves its field unmarked

**Applied on 28 December** to `~/norms-web` and live for the next version: `site-display-faults-unanswered-send-frozen.patch`.

- **Seen on the release candidate** (German, keyboard focus, EN 1997 category): 6 refused and marked, 3 taken, 4 refused: sentence and mark words appear, then vanish; the field shows 4, the document holds 3. The next 3 is taken.
- **Proved in jsdom:** on the built code, a dispatch that never settles, one that rejects, and a refusal followed by an unanswered commit each leave the field showing an unheld value without a mark (stepper and number field, 6 of 6 cases fail).
- **Not proved:** that this is what the served site does. It fits: had the send after the refusal been answered, the 500 ms rule would have marked the field.
- **Rule:** a rejection counts as answered; while an answer is missing, an unpublished value is marked after 5 s; any publication or new send ends the mark. Law 24 of 24 with the patch.
