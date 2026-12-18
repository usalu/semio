export function refusedRegistryDiscovery(line) {
  return /^\[mcp registry\] (?:skipping plugin |catalog compile failed|.*gateway-only capabilities$)/u.test(line);
}

export function catalogNotifications() {
  let next = Promise.withResolvers();
  const terminal = Promise.withResolvers();
  return {
    current: () => next.promise,
    terminal: terminal.promise,
    failed: message => terminal.resolve(Error(message)),
    changed: () => {
      const previous = next;
      next = Promise.withResolvers();
      previous.resolve();
    },
  };
}

export async function awaitCatalogPublication(notifications, milliseconds, observe) {
  const timeout = Promise.withResolvers();
  const failure = notifications.terminal.then(error => { throw error; });
  let waiting = "initial discovery";
  const timer = setTimeout(() => timeout.reject(Error(`No complete Semio catalog within ${milliseconds} ms (${waiting})`)), milliseconds);
  try {
    for (;;) {
      const changed = notifications.current();
      const publication = await Promise.race([observe(), failure, timeout.promise]);
      if (publication.value !== undefined) return publication.value;
      waiting = publication.waiting;
      await Promise.race([changed, failure, timeout.promise]);
    }
  } finally {
    clearTimeout(timer);
  }
}
