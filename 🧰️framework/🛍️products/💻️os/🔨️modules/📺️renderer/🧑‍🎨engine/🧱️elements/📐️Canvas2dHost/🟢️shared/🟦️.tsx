/** 🟢️ The shared declarations of Canvas2dHost. */
/** 🎥️ Quiet time (ms) after the last camera input that has no release of its own (wheel, keys) before the camera is committed to the guest. */
export const CAMERA_SYNC_DEBOUNCE_MS = 120;

/** 🎥️ When a locally moving camera reaches the guest. */
export type CameraCommitV1 = {
  /** 🕰️ The camera moved: commit it after the quiet time, or on release while the surface is pressed. */
  readonly due: () => void;
  /** 🚿️ Commit whatever the guest has not received, now. */
  readonly flush: () => void;
  readonly abandon: () => void;
  readonly pending: () => boolean;
  /** 👂️ Holds commits while a pointer presses the surface, commits on its release and ahead of the next pointer press or key anywhere. */
  readonly watch: (surface: () => Node | null) => () => void;
};

/** 🎥️ The one camera commit schedule of the 2D and 3D hosts: no guest turn while the camera moves under a press, none stale once it rests. `publish` gets `urgent` when a queued camera must overtake nothing. */
export function createCameraCommitV1(publish: (urgent: boolean) => void): CameraCommitV1 {
  const held = new Set<number>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let release: ReturnType<typeof setTimeout> | undefined;
  let due = false;
  let queued = false;
  const stop = () => {
    clearTimeout(timer);
    timer = undefined;
  };
  const send = (urgent: boolean) => {
    stop();
    due = false;
    queued = !urgent;
    publish(urgent);
  };
  const flush = () => {
    if (due || queued) send(true);
  };
  return {
    due: () => {
      due = true;
      stop();
      if (held.size === 0) timer = setTimeout(() => send(false), CAMERA_SYNC_DEBOUNCE_MS);
    },
    flush,
    abandon: () => {
      stop();
      clearTimeout(release);
      due = false;
      queued = false;
    },
    pending: () => due,
    watch: (surface) => {
      const down = (event: PointerEvent) => {
        clearTimeout(release);
        release = undefined;
        flush();
        if (!(event.target instanceof Node) || !surface()?.contains(event.target)) return;
        held.add(event.pointerId);
        stop();
      };
      const up = (event: PointerEvent) => {
        if (held.delete(event.pointerId) && held.size === 0) release = setTimeout(() => { release = undefined; if (held.size === 0) flush(); });
      };
      const key = (event: KeyboardEvent) => {
        if (!event.repeat) flush();
      };
      const blur = () => {
        clearTimeout(release);
        release = undefined;
        held.clear();
        flush();
      };
      window.addEventListener("pointerdown", down, true);
      window.addEventListener("pointerup", up, true);
      window.addEventListener("pointercancel", up, true);
      window.addEventListener("keydown", key, true);
      window.addEventListener("blur", blur);
      return () => {
        window.removeEventListener("pointerdown", down, true);
        window.removeEventListener("pointerup", up, true);
        window.removeEventListener("pointercancel", up, true);
        window.removeEventListener("keydown", key, true);
        window.removeEventListener("blur", blur);
        clearTimeout(release);
        release = undefined;
        held.clear();
      };
    },
  };
}

export const DRAG_OVER_THROTTLE_MS = 50;

export const DRAG_OVER_THROTTLE_DISTANCE = 4;

export function clientPointOverRect(clientX: number, clientY: number, rect: DOMRect): boolean {
  return clientX >= rect.left && clientX <= rect.right && clientY >= rect.top && clientY <= rect.bottom;
}
