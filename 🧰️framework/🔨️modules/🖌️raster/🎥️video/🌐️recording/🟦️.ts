/** 🎞️ Canvas stream capture and terminal-frame pacing for browser MP4 recordings. */
import { sleepUnlessAborted } from "../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📹️ Uses manually paced frames when available and a timed canvas stream otherwise. */
export function canvasVideoStream(canvas: HTMLCanvasElement, fps: number): { stream: MediaStream; track: CanvasCaptureMediaStreamTrack } {
  const manual = canvas.captureStream(0);
  const manualTrack = manual.getVideoTracks()[0] as CanvasCaptureMediaStreamTrack | undefined;
  if (manualTrack?.requestFrame !== undefined) return { stream: manual, track: manualTrack };
  manualTrack?.stop();
  const stream = canvas.captureStream(fps);
  const track = stream.getVideoTracks()[0] as CanvasCaptureMediaStreamTrack | undefined;
  if (track === undefined) throw new Error("Canvas capture returned no video track");
  return { stream, track };
}

/** 🖼️ Requests a duplicate of the last picture after its display interval and lets the canvas present it before recording stops. */
export async function holdRecordingTail(context: CanvasRenderingContext2D, track: CanvasCaptureMediaStreamTrack, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  context.save();
  try {
    context.globalCompositeOperation = "copy";
    context.drawImage(context.canvas, 0, 0);
    track.requestFrame?.();
  } finally { context.restore(); }
  await sleepUnlessAborted(34, signal);
  signal?.throwIfAborted();
}
