/** ⏯️ The playback clock: no autoplay, loop and end, seeking, stepping, rest and clips that change underneath. */
import { expect, test } from "bun:test";
import { AnimationAction, AnimationClip, AnimationMixer, LoopOnce, LoopRepeat, Object3D } from "three";
import { createRigTransportStore, reduceRigTransport, RIG_TRANSPORT_REST, type RigTransportEvent } from "../../⏯️transport/🟦️.ts";
import zeroDuration from "../../🧫️fixtures/⏯️.json";

const clip = { id: "animation-0", name: "", duration: 2, channels: [], disabled: null };
const run = (...events: RigTransportEvent[]) => events.reduce(reduceRigTransport, RIG_TRANSPORT_REST);
const ready: RigTransportEvent = { type: "clips", clips: [clip] };

test("clips arrive stopped and unposed", () => expect(run(ready)).toMatchObject({ clip: "animation-0", duration: 2, playing: false, posed: false, time: 0 }));

test("looping time matches three.js", () => {
  const root = new Object3D();
  const mixer = new AnimationMixer(root);
  const action: AnimationAction = mixer.clipAction(new AnimationClip("x", 2, []));
  action.setLoop(LoopRepeat, Infinity).play();
  let state = run(ready, { type: "toggle" }, { type: "speed", speed: 1.5 });
  action.timeScale = 1.5;
  for (let tick = 0; tick < 39; tick += 1) {
    state = reduceRigTransport(state, { type: "advance", seconds: 0.1 });
    mixer.update(0.1);
    expect(state.time).toBeCloseTo(action.time, 9);
  }
});

test("without loop it halts at the end and play starts over", () => {
  const ended = run(ready, { type: "loop", loop: false }, { type: "seek", time: 1.9 }, { type: "toggle" }, { type: "advance", seconds: 0.2 });
  expect(ended).toMatchObject({ time: 2, playing: false, posed: true });
  expect(reduceRigTransport(ended, { type: "toggle" })).toMatchObject({ time: 0, playing: true });
});

test("stop rests, steps pause and stay in range, a long gap does not jump", () => {
  expect(run(ready, { type: "toggle" }, { type: "stop" })).toMatchObject({ playing: false, posed: false, time: 0 });
  expect(run(ready, { type: "toggle" }, { type: "step", frames: 3 })).toMatchObject({ playing: false, posed: true, time: 0.1 });
  expect(run(ready, { type: "step", frames: -1 }).time).toBe(0);
  expect(run(ready, { type: "toggle" }, { type: "advance", seconds: 60 }).time).toBe(0.25);
  expect(run(ready, { type: "seek", time: Number.NaN }).posed).toBe(false);
});

test("disabled or vanished clips stop playback; the store tells only real changes", () => {
  expect(run(ready, { type: "toggle" }, { type: "clips", clips: [{ ...clip, disabled: "data" }] })).toMatchObject({ clip: null, playing: false, posed: false });
  expect(run(ready, { type: "toggle" }, { type: "clips", clips: [{ ...clip, duration: 0.5 }] })).toMatchObject({ clip: "animation-0", duration: 0.5, playing: true });
  const store = createRigTransportStore();
  let told = 0;
  store.subscribe(() => (told += 1));
  store.send({ type: "toggle" });
  store.send(ready);
  store.send(ready);
  expect(told).toBe(1);
});

test("editing or selecting a single-key clip takes playback to its finite rest time", () => {
  const start = { ...clip, duration: zeroDuration.initialDuration };
  const pose = { ...clip, duration: zeroDuration.nextDuration };
  const initial = run({ type: "clips", clips: [start] }, { type: "seek", time: zeroDuration.initialTime }, { type: "toggle" });
  const transitions: RigTransportEvent[] = [
    { type: "clips", clips: [pose] },
    { type: "select", clip: { ...pose, id: "animation-1" } },
  ];
  const mixer = new AnimationMixer(new Object3D());
  const action = mixer.clipAction(new AnimationClip("single key", zeroDuration.nextDuration, []));
  action.setLoop(LoopOnce, 1).clampWhenFinished = true;
  action.play();
  mixer.update(zeroDuration.advanceSeconds);
  expect(action.time).toBe(zeroDuration.expected.time);
  expect(action.isRunning()).toBe(zeroDuration.expected.playing);
  for (const transition of transitions) {
    const changed = reduceRigTransport(initial, transition);
    expect(reduceRigTransport(changed, { type: "advance", seconds: zeroDuration.advanceSeconds })).toMatchObject(zeroDuration.expected);
  }
});
