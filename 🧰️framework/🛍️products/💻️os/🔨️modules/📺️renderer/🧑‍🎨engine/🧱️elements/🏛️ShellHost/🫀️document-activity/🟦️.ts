/** 🫀️ What the backbone worker last told about each open document session, for whoever holds that session without showing
 * it: its sync status and a signal whenever its content or status moved. Held per session object, so it ends with it. */
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";

type Activity = { status: ArtifactSyncStatus | null; reports: number; listeners: Set<() => void> };

const activities = new WeakMap<object, Activity>();

const activityOf = (session: object): Activity => {
  let activity = activities.get(session);
  if (activity === undefined) activities.set(session, (activity = { status: null, reports: 0, listeners: new Set() }));
  return activity;
};

/** 📶️ Records the status a session reported; without one, only that its content moved. */
export function noteDocumentActivityV1(session: object, status?: ArtifactSyncStatus): void {
  const activity = activityOf(session);
  if (status !== undefined) {
    activity.status = status;
    activity.reports += 1;
  }
  for (const listener of [...activity.listeners]) listener();
}

/** 🔎️ The latest status of a session and how many it has reported. */
export function documentActivityV1(session: object): Readonly<{ status: ArtifactSyncStatus | null; reports: number }> {
  const { status, reports } = activityOf(session);
  return { status, reports };
}

/** 👂️ Calls `listener` whenever the session moves; answers how to stop. */
export function watchDocumentActivityV1(session: object, listener: () => void): () => void {
  const { listeners } = activityOf(session);
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
