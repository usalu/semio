/** 🧬️ Remodeling frame cursor. */
export interface RemodelingFrameCursor {
  streamId?: string | null;
  frameIndex: number;
}

/** 🧬️ Exact Remodeling Frames window configuration. */
export interface RemodelingFramesWindowConfig {
  frameCursor: RemodelingFrameCursor;
}

/** 🧬️ A field change to one exact Frames window configuration. */
export type RemodelingFramesWindowConfigMutation = { kind: "set-frame-cursor"; frame_cursor: RemodelingFrameCursor };

/** 🔁️ Applies one Frames window configuration mutation. */
export const applyRemodelingFramesWindowConfigMutation = (_base: RemodelingFramesWindowConfig, mutation: RemodelingFramesWindowConfigMutation): RemodelingFramesWindowConfig => ({ frameCursor: structuredClone(mutation.frame_cursor) });
