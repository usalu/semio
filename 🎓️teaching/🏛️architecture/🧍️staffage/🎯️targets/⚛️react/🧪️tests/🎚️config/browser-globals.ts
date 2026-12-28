/** 🧰️ Uses the view's fallback in jsdom, whose lack of browser workers can be masked by the test runner's native Worker. */
Object.defineProperty(globalThis, "Worker", { value: undefined, configurable: true, writable: true });
