/** ⏱️ The frame rate of presence, apart from the socket that sends the frames: what the client's pointer and camera relays pace themselves by, without the socket and the rooms behind it. */

/** 🎞️ The most state frames a room sends per second (design §15: pointer frames ≤ 15 Hz). */
export const PRESENCE_FRAME_HZ = 15;

/** ⏱️ The least time between two state frames of one room. */
export const PRESENCE_FRAME_INTERVAL_MS = Math.ceil(1000 / PRESENCE_FRAME_HZ);
