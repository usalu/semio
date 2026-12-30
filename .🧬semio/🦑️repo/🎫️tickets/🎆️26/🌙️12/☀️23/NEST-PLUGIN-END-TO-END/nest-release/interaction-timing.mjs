/** Measures only browser-admitted entries whose start lies inside the explicit interaction period. */
export async function startInteractionTiming(page) {
  await page.evaluate(() => {
    const key = '__semioInteractionTiming';
    const previous = window[key];
    if (previous) for (const observer of previous.observers) observer.disconnect();
    const supported = typeof PerformanceObserver === 'function' && Array.isArray(PerformanceObserver.supportedEntryTypes) ? [...PerformanceObserver.supportedEntryTypes] : [];
    const state = window[key] = { start: null, end: null, supported, observers: [], unavailable: [],
      longtask: { count: 0, maximumDurationMs: 0 }, event: { count: 0, maximumDurationMs: 0, maximumInputDelayMs: 0 } };
    const consume = entries => {
      for (const entry of entries) {
        if (state.start === null || entry.startTime < state.start || (state.end !== null && entry.startTime >= state.end)) continue;
        const target = state[entry.entryType];
        if (!target) continue;
        target.count++;
        target.maximumDurationMs = Math.max(target.maximumDurationMs, entry.duration);
        if (entry.entryType === 'event') target.maximumInputDelayMs = Math.max(target.maximumInputDelayMs, Math.max(0, entry.processingStart - entry.startTime));
      }
    };
    state.consume = consume;
    for (const type of ['longtask', 'event']) {
      if (!supported.includes(type)) { state.unavailable.push(type); continue; }
      try {
        const observer = new PerformanceObserver(list => consume(list.getEntries()));
        observer.observe(type === 'event' ? { type, durationThreshold: 16 } : { type });
        state.observers.push(observer);
      } catch { state.unavailable.push(type); }
    }
    state.start = performance.now();
  });
}

/** Ends the period before a bounded delivery flush; no threshold is applied to the result. */
export async function stopInteractionTiming(page) {
  return page.evaluate(async () => {
    const key = '__semioInteractionTiming', state = window[key];
    if (!state || state.start === null || state.end !== null) throw new Error('Interaction timing is not active');
    state.end = performance.now();
    await Promise.race([new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))), new Promise(resolve => setTimeout(resolve, 250))]);
    for (const observer of state.observers) { state.consume(observer.takeRecords()); observer.disconnect(); }
    delete window[key];
    return { timeOriginMs: performance.timeOrigin, startMs: state.start, endMs: state.end,
      durationMs: state.end - state.start, supportedEntryTypes: state.supported, unavailableEntryTypes: state.unavailable,
      eventDurationThresholdMs: 16, deliveryFlushMaximumMs: 250, longtask: state.longtask, event: state.event };
  });
}
