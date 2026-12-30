export type Unit = Readonly<{key:string;source:string;profile:string}>;
export type Sample = Readonly<{unit:string;source:string;profile:string;attempt:string;observedAttempt:string;pid:number;observedPid:number;start:string;observedStart:string;boot:string;observedBoot:string;exit:number;pressure:boolean;metric:string;owner:string;bytes:number}>;
export function selectOwnedBacking(unit:Unit, baseline:number, samples:readonly Sample[]):number {
  if (!Number.isSafeInteger(baseline) || baseline < 0 || !unit.key || !unit.source || !unit.profile) throw new Error("invalid unit or baseline");
  let selected=baseline;
  for (const s of samples) {
    if (s.unit !== unit.key || s.source !== unit.source || s.profile !== unit.profile || !s.attempt || s.attempt !== s.observedAttempt || !Number.isSafeInteger(s.pid) || s.pid < 1 || s.pid !== s.observedPid || !s.start || s.start !== s.observedStart || !s.boot || s.boot !== s.observedBoot || s.exit !== 143 || s.pressure !== true || s.metric !== "owned-backing" || s.owner !== "qualified-warden-adapter" || !Number.isSafeInteger(s.bytes) || s.bytes < 1) continue;
    selected=Math.max(selected,s.bytes);
  }
  return selected;
}
