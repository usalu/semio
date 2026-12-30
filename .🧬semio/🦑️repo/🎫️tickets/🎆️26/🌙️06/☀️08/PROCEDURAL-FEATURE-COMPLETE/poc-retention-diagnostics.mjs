/** 🧾️ Selects runtime evidence without admitting unrelated console messages. */
export function retentionConsoleRelevant(text) {
  return /\[TRACE\]|preview|evaluat|operator|latch|document|scene|^\[os-shell\] stale-retry /i.test(text);
}

/** 🧾️ Retains chronological tail and operation events independently when verbose actor traces fill the tail. */
export function boundedTrace(capacity, maximumText) {
  const ring = () => {
    const events = [];
    let next = 0, dropped = 0;
    return {
      add(event) {
        if (events.length === capacity) dropped++;
        events[next] = event;
        next = (next + 1) % capacity;
      },
      snapshot() {
        const start = events.length === capacity ? next : 0;
        return { events: events.slice(start).concat(events.slice(0, start)), dropped };
      },
    };
  };
  const tail = ring(), priority = ring();
  return {
    add(event) {
      const row = { ...event, text: event.text.slice(0, maximumText) };
      tail.add(row);
      if (event.level === "error" || event.level === "warning" ||
          /^\[os-shell\] stale-retry |flow-extension-[\w-]+\.evaluate|interactive-job\.stale|stale immutable document|tick[- ](?:key|latch)|evaluation status/i.test(event.text)) {
        priority.add(row);
      }
    },
    snapshot() {
      const important = priority.snapshot();
      return { ...tail.snapshot(), priority: important.events, priorityDropped: important.dropped };
    },
  };
}
