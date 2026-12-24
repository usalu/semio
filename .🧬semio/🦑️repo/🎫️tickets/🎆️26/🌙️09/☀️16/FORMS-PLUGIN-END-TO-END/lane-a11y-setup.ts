/** 🪟️ jsdom has no ResizeObserver; suites that do not stub one get an inert observer. */
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
