/** 🔎 Matches a new notice event with the exact currently visible direct message. */
export function freshHiddenNotice(events, before, visibleMessages, expected) {
  return events.slice(before).some(text => text.split("|").slice(1).join("|").startsWith(expected)) && visibleMessages.some(text => text === expected);
}
