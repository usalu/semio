import { readFile } from "node:fs/promises";
import { Matrix4, Vector3, Box3, BufferGeometry, Float32BufferAttribute } from "three";
import { MeshBVH } from "three-mesh-bvh";
import { VERTEX_STRIDE } from "@semio-tech/framework-3d-js/model/viewer";
import { INITIAL_STATE, advance, apply, choreographDetailed, pointBodies } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import { bakePose, loadFigure, clipKey, placementInto, poseFigure } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
/** 🥅 Bakes the actual shared static net posts into one world-space triangle tree. */
async function renderedPosts(netHeight: "men" | "women") {
  const pose = netHeight === "men" ? "men-2-43" : "women-2-24";
  const {
    asset
  } = JSON.parse(await readFile("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/volleyball-net-system/🔣️.json", "utf8"));
  const net = await loadFigure({
    asset,
    scale: 100,
    clips: [],
    poses: [pose]
  });
  const matrices = new Float32Array(net.rigidNodes.length * 16),
    place = new Float32Array(16);
  placementInto(place, 0, 0, 0, 0, 0);
  poseFigure(net, bakePose(net, pose), 0, null, 0, 0, place, 0, matrices, 0, new Float32Array(net.jointRows * 16), 0);
  const pts: number[] = [];
  const bounds = new Map<string, Box3>();
  for (const [i, p] of net.scene.primitives.entries()) {
    const bone = net.surfaceOf[p.materialIndex]?.bone;
    if (!bone?.startsWith("post-") || p.mode !== "triangles") continue;
    const box = bounds.get(bone) ?? new Box3();
    bounds.set(bone, box);
    if (net.skinned[i]) throw Error("Skinned net post");
    const matrix = new Matrix4().fromArray(matrices, net.rowOfPrimitive[i]! * 16);
    for (let k = p.indexStart; k < p.indexStart + p.indexCount; k++) {
      const index = net.scene.indices[k]! * VERTEX_STRIDE;
      const v = new Vector3().fromArray(net.scene.vertices, index).applyMatrix4(matrix);
      box.expandByPoint(v);
      pts.push(v.x, v.y, v.z);
    }
  }
  if (!pts.length) throw Error("No post triangles");
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(pts, 3));
  return {
    tree: new MeshBVH(geometry),
    bounds: [...bounds.values()]
  };
}
const scenarios = [
  ["indoor", "men", 1, 3, "them", "kill", 0],
  ["indoor", "men", 1, 5, "us", "error", 0],
  ["indoor", "women", 1, 3, "them", "blocked", 0],
  ["indoor", "women", 1, 5, "us", "dug", 0],
  ["indoor", "men", 2, 4, "them", "error", 0],
  ["indoor", "men", 2, 6, "us", "blocked", 0],
  ["indoor", "women", 2, 4, "them", "dug", 0],
  ["indoor", "women", 2, 6, "us", "kill", 0],
  ["indoor", "men", 3, 5, "them", "blocked", 0],
  ["indoor", "men", 3, 1, "us", "dug", 0],
  ["indoor", "women", 3, 5, "them", "kill", 0],
  ["indoor", "women", 3, 1, "us", "error", 0],
  ["indoor", "men", 4, 6, "them", "dug", 0],
  ["indoor", "men", 4, 2, "us", "kill", 0],
  ["indoor", "women", 4, 6, "them", "error", 0],
  ["indoor", "women", 4, 2, "us", "blocked", 0],
  ["indoor", "men", 5, 1, "them", "kill", 0],
  ["indoor", "men", 5, 3, "us", "error", 0],
  ["indoor", "women", 5, 1, "them", "blocked", 0],
  ["indoor", "women", 5, 3, "us", "dug", 0],
  ["indoor", "men", 6, 2, "them", "error", 0],
  ["indoor", "men", 6, 4, "us", "blocked", 0],
  ["indoor", "women", 6, 2, "them", "dug", 0],
  ["indoor", "women", 6, 4, "us", "kill", 0]
] as const;
const additionalSwitches = process.argv.includes("--switches") ? (["men", "women"] as const).flatMap(height => ([1, 2] as const).flatMap(rotation => (["us", "them"] as const).flatMap(serving => (["kill", "dug"] as const).filter(outcome => height !== "men" || rotation !== 1 || serving !== "us" || outcome !== "kill").map(outcome => ["beach", height, rotation, undefined, serving, outcome, null] as const)))) : [];
for (const [discipline, netHeight, rotation, opponentRotation, serving, outcome, fixed] of [...scenarios, ...additionalSwitches]) {
  if (process.env.POSED_OPPONENT && String(opponentRotation) !== process.env.POSED_OPPONENT) continue;
  if (process.env.POSED_DISCIPLINE && discipline !== process.env.POSED_DISCIPLINE) continue;
  if (process.env.POSED_SERVING && serving !== process.env.POSED_SERVING) continue;
  let state = apply(INITIAL_STATE, {
    type: "StartMatch",
    discipline,
    netHeight,
    ...(opponentRotation ? {
      opponentRotation
    } : {}),
    system: discipline === "indoor" ? "5-1" : "beach-2",
    ourRole: discipline === "indoor" ? "S" : "P1",
    startRotation: rotation,
    serving,
    seed: 104 + rotation
  }).state;
  if (discipline === "beach") for (let i = 0; i < 6; i++) state = advance(state, pointBodies(state, i % 2 ? "away" : "home", i + 1));
  const server = state.serving === "home" ? "us" : "them",
    j = rotation + (outcome === "dug" ? 3 : outcome === "error" ? 4 : 0);
  const serves = discipline === "indoor" ? ["serve-float", "serve-topspin", "serve-jump-topspin", "serve-jump-float"] as const : ["serve-float", "serve-sky-ball", "serve-topspin"] as const;
  const ev = apply(state, {
    type: "PlayRally",
    choices: {
      attackOutcome: outcome,
      winner: outcome !== "kill" ? server : server === "us" ? "them" : "us",
      serveTechnique: serves[j % serves.length]!,
      receptionQuality: (["perfect", "good", "poor"] as const)[j % 3]!,
      setChoice: (["outside", "quick", "opposite", "pipe", "back-row"] as const)[j % 5]!
    }
  }).events.find(e => e.type === "RallyStarted")!;
  const {
    timeline
  } = choreographDetailed(state, ev.payload.plan, 81 + rotation);
  let nearest = Infinity,
    time = fixed ?? 0;
  if (fixed === null) for (let t = ev.payload.plan.landing.t; t <= timeline.durationS; t += 1 / 60) {
    const {
      players
    } = sampleTimeline(timeline, t);
    players.forEach((p, i) => players.slice(i + 1).forEach(q => {
      const dist = Math.hypot(p.position.x - q.position.x, p.position.z - q.position.z);
      if (dist < nearest) {
        nearest = dist;
        time = t;
      }
    }));
  }
  const full = process.argv.includes("--full");
  const start = full ? 0 : fixed === null ? ev.payload.plan.landing.t : time - 0.8;
  const end = full || fixed === null ? timeline.durationS : time + 0.8;
  const times = [...new Set([time, ...Array.from({
    length: Math.floor((end - start) * 60 + 1e-8) + 1
  }, (_, i) => start + i / 60)])];
  const frames = times.map(t => sampleTimeline(timeline, t));
  const assetId = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
  const {
    asset
  } = JSON.parse(await readFile("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/" + assetId + "/🔣️.json", "utf8"));
  const clips = [...new Set(frames.flatMap(f => f.players.flatMap(p => p.blend ? [p.clip, p.blend.clip] : [p.clip])))];
  const model = await loadFigure({
    asset,
    clips,
    mirrored: "all"
  });
  const mesh = new Map<number, {
    bone: string;
    box: Box3;
    triangles: number[];
    geometry: BufferGeometry;
    bvh?: MeshBVH;
  }>();
  for (const [i, pr] of model.scene.primitives.entries()) {
    const bone = model.surfaceOf[pr.materialIndex]?.bone ?? "";
    if (pr.mode !== "triangles") continue;
    if (!bone) throw Error("Rendered athlete surface has no bone: " + pr.material);
    if (model.skinned[i]) throw Error("Skinned surface needs a weighted proxy: " + bone);
    const row = model.rowOfPrimitive[i],
      box = mesh.get(row)?.box ?? new Box3();
    for (let v = pr.vertexStart; v < pr.vertexStart + pr.vertexCount; v++) box.expandByPoint(new Vector3().fromArray(model.scene.vertices, v * VERTEX_STRIDE));
    const part = mesh.get(row) ?? {
      bone,
      box,
      triangles: [],
      geometry: new BufferGeometry()
    };
    for (let k = pr.indexStart; k < pr.indexStart + pr.indexCount; k++) {
      const index = model.scene.indices[k] * VERTEX_STRIDE;
      part.triangles.push(model.scene.vertices[index], model.scene.vertices[index + 1], model.scene.vertices[index + 2]);
    }
    mesh.set(row, part);
  }
  if (!mesh.size) throw Error("Missing body geometry: " + model.surfaceOf.map(s => s?.bone));
  for (const part of mesh.values()) {
    part.geometry.setAttribute("position", new Float32BufferAttribute(part.triangles, 3));
    part.bvh = new MeshBVH(part.geometry);
    part.geometry.boundsTree = part.bvh;
  }
  const touched = new Map<string, {
    count: number;
    first: number;
    last: number;
    root: number;
    clips: string[];
  }>();
  const trialRadii = Array.from({
    length: 35
  }, (_, i) => (82 + i * 2) / 100);
  const trialFrames = trialRadii.map(() => 0);
  const staggers = [-0.4, -0.3, -0.2, 0.2, 0.3, 0.4];
  const staggerFrames = staggers.map(() => 0);
  const crossingTimes = new Map<string, number>();
  if (discipline === "beach") for (const track of timeline.players) {
    for (let i = 1; i < track.keys.length; i++) {
      const a = track.keys[i - 1]!,
        b = track.keys[i]!;
      if (a.timeS >= ev.payload.plan.landing.t && a.position.x < 0 !== b.position.x < 0) crossingTimes.set(track.id, a.timeS + (b.timeS - a.timeS) * a.position.x / (a.position.x - b.position.x));
    }
  }
  const posts = discipline === "beach" ? await renderedPosts(netHeight) : undefined;
  const postHits = new Map<string, number[]>();
  let beachNetMargin = Infinity;
  for (const frame of frames) {
    const {
      players
    } = frame;
    const posed = players.map(p => {
      const place = new Float32Array(16),
        matrices = new Float32Array(model.rigidNodes.length * 16);
      placementInto(place, 0, p.position.x, p.position.y, p.position.z, p.facingRad);
      const a = model.clips.get(clipKey(p.clip, p.mirror))!,
        b = p.blend ? model.clips.get(clipKey(p.blend.clip, p.blend.mirror))! : null;
      poseFigure(model, a, p.clipTimeS, b, p.blend?.clipTimeS ?? 0, p.blend?.weight ?? 0, place, 0, matrices, 0, new Float32Array(model.jointRows * 16), 0);
      return [...mesh].map(([row, part]) => {
        const {
          bone,
          box
        } = part;
        const m = new Matrix4().fromArray(matrices, row * 16),
          min = box.min,
          max = box.max;
        const origin = min.clone().applyMatrix4(m);
        const axes = [new Vector3(max.x, min.y, min.z), new Vector3(min.x, max.y, min.z), new Vector3(min.x, min.y, max.z)].map(v => v.applyMatrix4(m).sub(origin));
        const center = box.getCenter(new Vector3()).applyMatrix4(m);
        const radius = Math.max(...[-1, 1].flatMap(a => [-1, 1].flatMap(b => [-1, 1].map(c => {
          const pt = center.clone().addScaledVector(axes[0], a / 2).addScaledVector(axes[1], b / 2).addScaledVector(axes[2], c / 2);
          return Math.hypot(pt.x - p.position.x, pt.z - p.position.z);
        }))));
        return {
          bone,
          axes,
          center,
          radius,
          m,
          part
        };
      });
    });
    if (posts && frame.timeS > ev.payload.plan.landing.t) {
      for (const [i, figure] of posed.entries()) for (const body of figure) {
        const world = body.part.box.clone().applyMatrix4(body.m);
        if (posts.bounds.some(box => world.intersectsBox(box)) && posts.tree.intersectsGeometry(body.part.geometry, body.m)) {
          const key = [players[i]!.id, body.bone].join("/");
          const hits = postHits.get(key) ?? [];
          hits.push(frame.timeS);
          postHits.set(key, hits);
        }
        const crossing = crossingTimes.get(players[i]!.id);
        if (crossing === undefined || Math.abs(frame.timeS - crossing) > 1) continue;
        for (const box of posts.bounds) {
          if (world.min.x <= box.max.x && world.max.x >= box.min.x && world.max.y >= box.min.y && world.min.y <= box.max.y) {
            const side = 0.5 * (box.max.z + box.min.z) > 0 ? 1 : -1;
            const onSameSide = 0.5 * (world.max.z + world.min.z) * side > 0;
            if (onSameSide) beachNetMargin = Math.min(beachNetMargin, side > 0 ? world.min.z - box.max.z : box.min.z - world.max.z);
          }
        }
      }
    }
    const results = [];
    for (let i = 0; i < players.length; i++) for (let j = i + 1; j < players.length; j++) {
      const p = players[i],
        q = players[j];
      const root = Math.hypot(p.position.x - q.position.x, p.position.z - q.position.z);
      if (root > 3 && root > Math.max(...posed[i].map(x => x.radius)) + Math.max(...posed[j].map(x => x.radius))) continue;
      const pair = process.env.POSED_PAIR ?? (discipline === "beach" ? "away-p1/away-p2" : opponentRotation ? "home-s/home-mb2" : "home-oh1/home-mb2");
      const focus = process.argv.includes("--trials") && pair === [p.id, q.id].join("/");
      const gap = {
        core: Infinity,
        foot: Infinity
      };
      for (const a of posed[i]) for (const b of posed[j]) {
        const core = (bone: string) => ["pelvis", "chest", "torso"].includes(bone);
        const measured = (bone: string) => core(bone) || /^(foot|toe)-/.test(bone);
        const group = core(a.bone) && core(b.bone) ? "core" : "foot";
        if ((!measured(a.bone) || !measured(b.bone)) && a.center.distanceTo(b.center) > (a.axes.reduce((n, x) => n + x.length(), 0) + b.axes.reduce((n, x) => n + x.length(), 0)) / 2) continue;
        const axes = [...a.axes.flatMap(x => b.axes.map(y => x.clone().cross(y))), ...[a, b].flatMap(u => u.axes.map((x, k) => x.clone().cross(u.axes[(k + 1) % 3])))];
        const delta = a.center.clone().sub(b.center);
        const clearance = Math.max(...axes.filter(x => x.lengthSq() > 1e-14).map(x => {
          x.normalize();
          return Math.abs(x.dot(delta)) - [...a.axes, ...b.axes].reduce((r, d) => r + Math.abs(x.dot(d)) / 2, 0);
        }));
        if (measured(a.bone) && measured(b.bone)) gap[group] = Math.min(gap[group], clearance);
        if (clearance <= 0 && a.part.bvh!.intersectsGeometry(b.part.geometry, a.m.clone().invert().multiply(b.m))) {
          const key = [p.id, q.id, a.bone, b.bone].join("/");
          const hit = touched.get(key) ?? {
            count: 0,
            first: Infinity,
            last: -Infinity,
            root: Infinity,
            clips: [p.clip, q.clip]
          };
          hit.count++;
          hit.first = Math.min(hit.first, frame.timeS);
          hit.last = Math.max(hit.last, frame.timeS);
          hit.root = Math.min(hit.root, root);
          touched.set(key, hit);
        }
      }
      if (focus && root > 0) for (const [k, r] of [...trialRadii, ...staggers].entries()) {
        const stagger = k >= trialRadii.length;
        const delta = new Vector3(q.position.x - p.position.x, 0, q.position.z - p.position.z).multiplyScalar(Math.max(0, (stagger ? 0.80 : r) - root) / root);
        if (stagger) delta.x += r;
        const overlaps = posed[i].some(a => posed[j].some(b => {
          const moved = b.center.clone().add(delta);
          if (moved.distanceTo(a.center) > (a.axes.reduce((n, x) => n + x.length(), 0) + b.axes.reduce((n, x) => n + x.length(), 0)) / 2) return false;
          const t = new Matrix4().makeTranslation(delta.x, 0, delta.z).multiply(b.m);
          return a.part.bvh!.intersectsGeometry(b.part.geometry, a.m.clone().invert().multiply(t));
        }));
        if (overlaps) {
          if (stagger) staggerFrames[k - trialRadii.length]++;else trialFrames[k]++;
        }
      }
      results.push({
        ids: [p.id, q.id],
        clips: [p.clip, q.clip],
        root,
        ...gap
      });
    }
    const radii = Object.fromEntries([...new Set(posed[0].map(x => x.bone))].map(bone => [bone, Math.max(...posed.flat().filter(x => x.bone === bone).map(x => x.radius))]));
    if (frame.timeS === time) console.log(JSON.stringify({
      discipline,
      netHeight,
      rotation,
      opponentRotation,
      serving,
      outcome,
      time,
      radii,
      closestRoot: results.sort((a, b) => a.root - b.root)[0],
      closestCore: results.sort((a, b) => a.core - b.core)[0],
      closestFoot: results.sort((a, b) => a.foot - b.foot)[0]
    }));
  }
  console.log(JSON.stringify({
    discipline,
    netHeight,
    rotation,
    opponentRotation,
    serving,
    outcome,
    start,
    end,
    frameCount: frames.length,
    ...(!process.argv.includes("--trials") ? {} : {
      testedRootFloors: Object.fromEntries(trialRadii.map((r, k) => [r, trialFrames[k]])),
      testedDepthStaggersAt080: Object.fromEntries(staggers.map((r, k) => [r, staggerFrames[k]]))
    }),
    ...(discipline === "beach" ? {
      beachNetMargin,
      postHits: [...postHits].map(([key, times]) => [key, times.length, Math.min(...times), Math.max(...times)])
    } : {}),
    intersections: [...touched]
  }));
  if (touched.size || postHits.size) process.exitCode = 1;
}
