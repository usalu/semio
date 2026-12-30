const intervals = {
  inputDeliveryMs: ["interactionStart", "lastInputDelivered"],
  deliveryToTargetMs: ["lastInputDelivered", "targetObserved"],
  targetToPaintMs: ["targetObserved", "editedPaint"],
  interactionToPaintMs: ["interactionStart", "editedPaint"],
  reloadNavigationMs: ["reloadStart", "reloadNavigation"],
  reloadToGraphMs: ["reloadStart", "graphRestored"],
  graphToRepaintMs: ["graphRestored", "reloadPaint"],
  reloadToRepaintMs: ["reloadStart", "reloadPaint"],
};
const names = new Set([...Object.values(intervals).flat(), "reloadedSliderObserved"]);

/** ⏱️ Records first observed phase checkpoints against one monotonic clock. */
export function createPhaseTimingsV1(clock = () => performance.now(), origin = clock()) {
  const checkpoints = {};
  return {
    mark(name) {
      if (!names.has(name)) throw new Error("Unknown smoke timing phase: " + name);
      if (Object.hasOwn(checkpoints, name)) return;
      checkpoints[name] = Math.round(clock() - origin);
    },
    snapshot() {
      const durations = {};
      for (const [name, [from, to]] of Object.entries(intervals)) if (Object.hasOwn(checkpoints, from) && Object.hasOwn(checkpoints, to)) durations[name] = checkpoints[to] - checkpoints[from];
      return { scope: "loopback browser observation", checkpoints: { ...checkpoints }, durations };
    },
  };
}
