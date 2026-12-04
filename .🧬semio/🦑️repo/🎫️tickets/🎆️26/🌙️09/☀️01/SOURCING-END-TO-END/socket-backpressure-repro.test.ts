import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";

class SlowSocket extends EventEmitter {
  destroyed = false;
  writable = true;
  writes: string[] = [];
  write(frame: string) { this.writes.push(frame); return false; }
}

function send(socket: SlowSocket, frame: string): Promise<void> {
  if (socket.destroyed || !socket.writable) return Promise.resolve();
  if (socket.write(frame)) return Promise.resolve();
  return new Promise(resolve => {
    const done = () => { socket.off("drain", done); socket.off("close", done); resolve(); };
    socket.once("drain", done);
    socket.once("close", done);
  });
}

for (const event of ["drain", "close"] as const) {
  test(`backpressured sends retain writes until ${event} and remove paired listeners`, async () => {
    const socket = new SlowSocket();
    socket.setMaxListeners(0);
    const pending = Array.from({ length: 64 }, (_, n) => send(socket, String(n)));
    expect(socket.writes).toHaveLength(64);
    expect(socket.listenerCount("drain")).toBe(64);
    expect(socket.listenerCount("close")).toBe(64);
    socket.emit(event);
    await Promise.all(pending);
    expect(socket.listenerCount("drain")).toBe(0);
    expect(socket.listenerCount("close")).toBe(0);
  });
}
