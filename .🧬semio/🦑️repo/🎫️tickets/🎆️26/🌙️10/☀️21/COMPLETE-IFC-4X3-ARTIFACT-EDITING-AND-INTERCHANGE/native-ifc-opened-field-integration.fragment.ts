// Ticket-only integration map; move the helper into the controlled adapter package before applying.
// In OpenedUiV1 and its package export:
fillDetailsText(selector: string, scope: DetailsScope, expected: string, value: string): Promise<void>;

// Inside openedUiOwnerV1, add to operations:
async fillDetailsText(selector, scope, expected, value) {
  await fillOwnedDetailsText(one, check, selector, scope, expected, value, policy.selectorTimeoutMs, policy.maxValueChars, policy.maxDetailsTextBytes);
},

// Add the matching tracked public method so finish, deadline and cancellation own it:
fillDetailsText: (selector, scope, expected, value) => track(() => operations.fillDetailsText(selector, scope, expected, value)),

// Add maxDetailsTextBytes: 1020 to the owned adapter policy. A product driver supplies
// DetailsScope from the current observed editor surface in the already-bound A or B session.
// The managed edit journey must dispatch that driver at its existing edit call sites,
// not perform edits from the observational witness callback.
