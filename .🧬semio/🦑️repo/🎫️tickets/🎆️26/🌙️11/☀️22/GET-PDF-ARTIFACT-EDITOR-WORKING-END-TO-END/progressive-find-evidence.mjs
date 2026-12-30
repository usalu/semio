const positions = { AlphaNeedle: [2, 600], BetaNeedle: [3, 500, 639] };
const fail = (category, reason) => ({ pass: false, category, reason });
const integer = value => Number.isSafeInteger(value) && value >= 0;

/** 🔍️ Checks the exact visible localized status against the owner-bound scan frontier and PDF oracle. */
export function validFindSample(sample, locale, requireInput = true) {
  const pages = positions[sample?.query];
  if (!pages || (requireInput && sample.input !== sample.query) || !integer(sample.scanned) || sample.scanned > 640 || sample.total !== 640 || !integer(sample.hits) ||
      sample.hits !== pages.filter(page => page <= sample.scanned).length || sample.complete !== (sample.scanned === 640) ||
      !sample.visible || !(sample.live === "polite" || sample.role === "status")) return false;
  if (sample.active !== null && (!integer(sample.active) || sample.active >= sample.hits)) return false;
  if (sample.hits === 0 && !sample.complete) {
    if (sample.scanned === 0) return sample.text === (locale === "en" ? "Searching…" : "Suche läuft…");
    return sample.text === (locale === "en" ? `Searching, ${sample.scanned} of 640 pages scanned` :
      `Suche läuft, ${sample.scanned} von 640 Seiten durchsucht`);
  }
  const count = sample.hits === 0 ? (locale === "en" ? "No matches" : "Keine Treffer") :
    sample.active !== null ? (sample.active + 1) + (locale === "en" ? " of " : " von ") + sample.hits :
    sample.hits === 1 ? (locale === "en" ? "1 match" : "1 Treffer") : sample.hits + (locale === "en" ? " matches" : " Treffer");
  const pending = locale === "en" ? " – searching, page " + sample.scanned + " of 640" : " – Suche läuft, Seite " + sample.scanned + " von 640";
  return sample.text === count + (sample.complete ? "" : pending);
}

/** 🧭️ Fails closed unless current query ownership and actual pending pointer gestures are witnessed. */
export function assessProgressiveFind(value) {
  if (!value || !["en", "de"].includes(value.locale) || value.fixtureVerified !== true) return fail("precondition", "independent-fixture-unverified");
  if (!value.ownerWitnessAvailable) return fail("precondition", "search-owner-witness-unavailable");
  const swap = value.supersede;
  if (!swap?.old || !swap?.latest || !Array.isArray(swap.samples)) return fail("precondition", "query-overlap-not-observed");
  if (swap.old.query !== "AlphaNeedle" || swap.old.complete !== false || swap.latest.query !== "BetaNeedle" ||
      !swap.old.epoch || !swap.latest.epoch || swap.old.epoch === swap.latest.epoch ||
      ["source", "instance", "document", "revision"].some(key => !swap.old[key] || swap.old[key] !== swap.latest[key]) ||
      swap.latest.acceptedWhileOldPending !== true || swap.latest.supersededPendingEpoch !== swap.old.epoch) return fail("precondition", "query-overlap-not-observed");
  if (!validFindSample(swap.old, value.locale, false)) return fail("failure", "dishonest-or-regressing-progress");
  if (!swap.samples.length || !swap.samples.some(row => row.complete === false)) return fail("precondition", "latest-pending-not-observed");
  let previous = -1;
  for (const row of swap.samples) {
    if (row.epoch !== swap.latest.epoch || row.query !== swap.latest.query || ["source", "instance", "document", "revision"].some(key => row[key] !== swap.latest[key])) return fail("failure", "superseded-query-published");
    if (!validFindSample(row, value.locale) || row.scanned < previous) return fail("failure", "dishonest-or-regressing-progress");
    previous = row.scanned;
  }
  if (!swap.samples.at(-1)?.complete || swap.samples.at(-1).hits !== 3) return fail("failure", "latest-query-did-not-complete");
  for (const [direction, query, page] of [["next", "BetaNeedle", 3], ["previous", "AlphaNeedle", 600]]) {
    const action = value.actions?.[direction], start = action?.pointerDown, result = action?.result;
    if (!start || !result || start.complete !== false || start.hits < 1 || start.active !== null || !start.enabled || !start.trusted || !start.epoch || ["source", "instance", "document", "revision"].some(key => !start[key])) return fail("precondition", direction + "-pending-gesture-not-observed");
    if (start.query !== query || !validFindSample(start, value.locale) || result.epoch !== start.epoch || ["source", "instance", "document", "revision"].some(key => result[key] !== start[key]) || result.query !== query || result.page !== page || result.complete !== true || result.hits !== positions[query].length) return fail("failure", direction + "-wrong-result");
    if (!Number.isFinite(action.elapsedMs) || action.elapsedMs < 0 || !Number.isFinite(action.maxHeartbeatGapMs) || action.maxHeartbeatGapMs < 0 || action.maxHeartbeatGapMs > 1000 || action.elapsedMs > 30_000 || action.dropped !== 0) return fail("failure", direction + "-unresponsive-or-unbounded-evidence");
  }
  if ((Array.isArray(value.errors) && value.errors.length > 0) || value.faults !== 0 || value.droppedEvidence !== 0) return fail("failure", "browser-or-evidence-fault");
  return { pass: true, category: "pass", reason: "progressive-find-owned-and-interactive" };
}
