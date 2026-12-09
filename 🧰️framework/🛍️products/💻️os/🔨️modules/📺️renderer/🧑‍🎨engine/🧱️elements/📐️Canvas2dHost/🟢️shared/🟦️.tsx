/** 🟢️ The shared declarations of Canvas2dHost. */
// 🐢️ `CAMERA_SYNC_DEBOUNCE_MS` is also referenced (unqualified) by `World3dHost`'s still-barrel-resident
// camera-dispatch debounce — exported so that outside reference keeps resolving after this extraction.
/** 🎥️ Quiet time (ms) after the last camera input before the camera is committed to the guest. The camera moves locally on every input; the commit is a window-config mutation that costs the guest hundreds of ms and a shell re-render, so it waits out a pause in the interaction instead of landing between two inputs of one gesture. */
export const CAMERA_SYNC_DEBOUNCE_MS = 800;

export const DRAG_OVER_THROTTLE_MS = 50;

export const DRAG_OVER_THROTTLE_DISTANCE = 4;

export function clientPointOverRect(clientX: number, clientY: number, rect: DOMRect): boolean {
  return clientX >= rect.left && clientX <= rect.right && clientY >= rect.top && clientY <= rect.bottom;
}
