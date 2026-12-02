/** 🛤️ Plans lateral passing lanes on the common choreography clock. */
import type { Vec3 } from "../../../📐️units/🟦️.ts";

/** 🥅 Distance from the centre to each padded pole of the shared indoor and beach net asset. */
export const NET_POST_Z = 5.5;

/** 🤾 Seconds a player spends blending out of a planted action into its next stance. */
export const STANCE_BLEND_S = 0.2;

interface Traveler {
  readonly team: "home" | "away";
  readonly mover: { posAt(t: number): Vec3 };
  readonly acts: readonly { technique: string; clipStart: number; clipEnd: number }[];
}

const ease = (u: number): number => {
  const x = Math.max(0, Math.min(1, u));
  return x * x * (3 - 2 * x);
};

/** 📏 Largest fraction of a steering change whose resulting speed or acceleration fits the bound. */
const permittedScale = (x: number, z: number, dx: number, dz: number, limit: number, scale: number): number => {
  const cap2 = Math.max(limit * limit, x * x + z * z);
  const sx = x + dx * scale, sz = z + dz * scale;
  if (sx * sx + sz * sz <= cap2 + 1e-10) return scale;
  const a = dx * dx + dz * dz, b = x * dx + z * dz;
  return Math.min(scale, (Math.sqrt(Math.max(0, b * b + a * (cap2 - x * x - z * z))) - b) / a);
};

/** 🚶 Reserves floor space throughout a run, tapering each diversion into the approach and recovery of planted clips. */
export function passingLanes(times: readonly number[], travelers: readonly Traveler[], rallyEnd: number, switched: boolean, serveContact: number, check: () => void): Vec3[][] {
  const end = times[times.length - 1]!;
  const routes = travelers.map(a => times.map(t => a.mover.posAt(t)));
  const mobility = travelers.map(a => times.map(t => {
    let weight = ease((t - serveContact) / 0.55) * ease((end - t) / 0.9);
    for (const act of a.acts) weight *= ease(Math.max(act.clipStart - t, t - act.clipEnd) / 0.9);
    return weight;
  }));
  const reach = travelers.map(a => times.map(t => {
    let extra = 0;
    for (const act of a.acts) extra = Math.max(extra, 0.45 * ease(1 - Math.max(act.clipStart - t, t - act.clipEnd) / 0.7));
    return extra;
  }));
  const blocks = travelers.map(a => {
    const acts = a.acts.filter(act => act.technique.startsWith("block"));
    return acts.length ? times.map(t => {
      const act = acts.find(a => t >= a.clipStart && t <= a.clipEnd + STANCE_BLEND_S);
      return act ? (t <= act.clipEnd ? "jump" : "turn") : undefined;
    }) : undefined;
  });
  const crossCourt = routes.map(route => route.map((_, k) => {
    const next = route[Math.min(k + 1, route.length - 1)]!, prev = route[Math.max(0, k - 1)]!;
    const dt = times[Math.min(k + 1, route.length - 1)]! - times[Math.max(0, k - 1)]!;
    const dx = next.x - prev.x, dz = next.z - prev.z;
    return Math.abs(dz) > 0.65 * Math.hypot(dx, dz) ? Math.sign(dz) * ease((Math.abs(dz) / dt - 0.3) / 0.45) : 0;
  }));
  const setRecovery = travelers.map(a => times.map(t => a.acts.some(act => act.technique.startsWith("set-") && t >= act.clipEnd && t <= act.clipEnd + 1.4)));
  const spike = travelers.map(a => times.map(t => a.acts.some(act => act.technique.startsWith("attack-spike") && t >= act.clipStart && t <= act.clipEnd)));
  const clearance = times.map(t => 0.9 + 0.16 * ease((t - rallyEnd) / 0.8));
  const span = 1.65;
  const recovery = mobility.map(weights => weights.map((w, k) => w * ease((times[k]! - rallyEnd + 0.5) / 0.5)));
  const solve = (recoveryOnly: boolean) => {
    const weights = recoveryOnly ? recovery : mobility;
    for (let pass = 0; pass < 24; pass++) {
      check();
      let changed = false;
      for (let i = 0; i < travelers.length; i++) for (let j = i + 1; j < travelers.length; j++) {
        const opponents = travelers[i]!.team !== travelers[j]!.team;
        const acrossNet = opponents && !switched;
        if (acrossNet && !recoveryOnly && !blocks[i] && !blocks[j]) continue;
        const a = routes[i]!, b = routes[j]!, wa = weights[i]!, wb = weights[j]!;
        const spacing = (k: number) => {
          if (opponents && times[k]! < rallyEnd) return blocks[i]?.[k] === "turn" || blocks[j]?.[k] === "turn" ? 1.52 : 1.32;
          if (acrossNet) return 1.4;
          const normal = clearance[k]! + Math.max(reach[i]![k]!, reach[j]![k]!);
          if (times[k]! >= rallyEnd || opponents) return normal;
          const crossing = Math.max(0, -crossCourt[i]![k]! * crossCourt[j]![k]!);
          const setting = (setRecovery[i]![k] && spike[j]![k]) || (spike[i]![k] && setRecovery[j]![k]);
          return Math.max(normal, 0.9 + 0.56 * crossing, setting ? 1.58 : 0);
        };
        let worst = 0, index = 0;
        for (let k = 1; k < times.length - 1; k++) {
          if (opponents && times[k]! < rallyEnd) {
            if (recoveryOnly || (!blocks[i]?.[k] && !blocks[j]?.[k])) continue;
          } else if (opponents && (switched ? times[k]! < rallyEnd + 1.2 : !recoveryOnly)) continue;
          const free = wa[k]! + wb[k]!;
          if (free < 0.02) continue;
          const deficit = (spacing(k) - Math.hypot(a[k]!.x - b[k]!.x, a[k]!.z - b[k]!.z)) * Math.min(free, 1);
          if (deficit > worst) { worst = deficit; index = k; }
        }
        if (worst < 0.005) continue;
        const k = index, t = times[k]!;
        let lo = k, hi = k;
        while (lo > 0 && times[lo]! > t - 0.15) lo--;
        while (hi < times.length - 1 && times[hi]! < t + 0.15) hi++;
        const dx = a[k]!.x - b[k]!.x, dz = a[k]!.z - b[k]!.z;
        const vx = (a[hi]!.x - b[hi]!.x) - (a[lo]!.x - b[lo]!.x);
        const vz = (a[hi]!.z - b[hi]!.z) - (a[lo]!.z - b[lo]!.z);
        let nx = -vz, nz = vx;
        if (Math.hypot(nx, nz) < 0.02) { nx = dx; nz = dz; }
        if (nx * dx + nz * dz < 0) { nx = -nx; nz = -nz; }
        const liveBlock = opponents && t < rallyEnd;
        if (acrossNet || liveBlock) { nx = travelers[i]!.team === "home" ? -1 : 1; nz = 0; }
        const norm = Math.hypot(nx, nz);
        nx = norm > 1e-8 ? nx / norm : 0;
        nz = norm > 1e-8 ? nz / norm : 1;
        const offset = Math.min(0.9, (spacing(k) - dx * nx - dz * nz) / Math.max(wa[k]! + wb[k]!, 0.65));
        while (lo > 0 && times[lo]! > t - span) lo--;
        while (hi < times.length - 1 && times[hi]! < t + span) hi++;
        for (const [route, free, sign, team] of [[a, wa, 1, travelers[i]!.team], [b, wb, -1, travelers[j]!.team]] as const) {
          if (liveBlock && blocks[route === a ? i : j]?.[k]) continue;
          const offsets: { x: number; z: number }[] = [];
          const towardNet = team === "home" ? nx * sign > 0 : nx * sign < 0;
          let scale = 1, lastVx = 0, lastVz = 0, lastDx = 0, lastDz = 0, lastDt = 0;
          for (let m = lo; m <= hi; m++) {
            const p = route[m]!, d = offset * free[m]! * sign * ease(1 - Math.abs(times[m]! - t) / span);
            const netWeight = towardNet ? (recoveryOnly ? 1 : ease(1 - (times[m]! - rallyEnd) / span)) : 0;
            const x = nx * d * (1 - netWeight * (1 - ease(Math.abs(p.x) / 0.95))), z = nz * d;
            if (switched && times[m]! >= rallyEnd) {
              const postZ = Math.abs(p.z) - NET_POST_Z;
              const distance = Math.hypot(p.x, postZ);
              const inward = -(x * p.x + z * Math.sign(p.z) * postZ);
              if (inward > 0) scale = Math.min(scale, Math.max(0, distance - 1.08) * distance / inward);
            }
            const prev = offsets[offsets.length - 1];
            offsets.push({ x, z });
            if (!prev) continue;
            const dt = times[m]! - times[m - 1]!;
            const vx = (p.x - route[m - 1]!.x) / dt, vz = (p.z - route[m - 1]!.z) / dt;
            const dx = (x - prev.x) / dt, dz = (z - prev.z) / dt;
            scale = permittedScale(vx, vz, dx, dz, 5.98, scale);
            if (lastDt > 0) scale = permittedScale(vx - lastVx, vz - lastVz, dx - lastDx, dz - lastDz, 34.8 * (dt + lastDt) / 2, scale);
            lastVx = vx; lastVz = vz; lastDx = dx; lastDz = dz; lastDt = dt;
          }
          for (let m = lo; m <= hi; m++) {
            const p = route[m]!, delta = offsets[m - lo]!;
            route[m] = { x: p.x + delta.x * scale, y: 0, z: p.z + delta.z * scale };
          }
        }
        changed = true;
      }
      if (!changed) break;
    }
  };
  solve(false);
  if (!switched) solve(true);
  return routes;
}
