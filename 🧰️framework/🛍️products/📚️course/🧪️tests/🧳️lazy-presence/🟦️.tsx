/** 🧳️ The presence the client starts with: it shows no room and opens no socket until its rooms have loaded on the side, then joins what the client shared meanwhile; a client that stopped before they arrived joins nothing.
 *
 * @see ../../🎯️targets/⚛️react/🔨️modules/👥️presence/🧳️lazy/🟦️.ts
 * @see ../🧰️presence-client-kit/🟦️.tsx — the sockets */
import { describe, expect, it, vi } from "vitest";
import { learnerTag } from "@semio-tech/course";
import { LazyPresence } from "../../🎯️targets/⚛️react/🔨️modules/👥️presence/🧳️lazy/🟦️.ts";
import { COURSE, FakeProctorSockets, ME, TIMING } from "../🧰️presence-client-kit/🟦️.tsx";

const self = { tag: learnerTag(ME), identity: { kind: "pseudonym" as const, handle: "Ada" } };
const input = { course: COURSE.id, self, at: { place: { screen: "home" as const }, room: true }, active: true };

describe("🧳️ lazy presence", () => {
  it("shows no room and opens no socket before its rooms have loaded, then joins what the client shared meanwhile and tells its listeners", async () => {
    const proctor = new FakeProctorSockets();
    const presence = new LazyPresence({ proctor: "", connect: proctor.connect, timing: TIMING });
    const heard = vi.fn();
    presence.subscribe(heard);
    presence.update(input);
    expect(presence.getSnapshot().roster).toBeUndefined();
    expect(proctor.sockets).toEqual([]);
    await vi.waitFor(() => expect(proctor.sockets.length).toBeGreaterThan(0));
    expect(proctor.at(COURSE.id).url).toContain(COURSE.id);
    expect(heard).toHaveBeenCalled();
    expect(presence.getSnapshot().tag).toBe(self.tag);
    presence.stop();
  });

  it("joins nothing when the client stopped before the rooms arrived", async () => {
    const proctor = new FakeProctorSockets();
    const presence = new LazyPresence({ proctor: "", connect: proctor.connect, timing: TIMING });
    presence.update(input);
    presence.stop();
    await new Promise((done) => setTimeout(done, 50));
    expect(proctor.sockets).toEqual([]);
  });

  it("passes later updates straight on", async () => {
    const proctor = new FakeProctorSockets();
    const presence = new LazyPresence({ proctor: "", connect: proctor.connect, timing: TIMING });
    await new Promise((done) => setTimeout(done, 50));
    presence.update(input);
    expect(proctor.sockets.length).toBeGreaterThan(0);
    presence.stop();
  });
});
