import {readFileSync} from "node:fs";import {createHash} from "node:crypto";
const pin=JSON.parse(readFileSync(new URL("./timer-browser-pin.json",import.meta.url),"utf8"));
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("timer browser anchor drift");return s.replace(a,b)}
export function build(){
 const before=readFileSync(pin.path,"utf8");if(createHash("sha256").update(before).digest("hex")!==pin.sha256)throw Error("timer browser preimage drift");
 let s=before;
 s=one(s,"type Timer = { id: bigint; cancel: () => void; first: boolean };","type Timer = { id: bigint; cancel: () => void; first: boolean; delivering: boolean };");
 s=one(s,"  const timers = new Set<Timer>();","  const timers = new Set<Timer>();\n  const byId = new Map<bigint, Set<Timer>>();");
 s=one(s,"    const timer: Timer = { id, cancel: () => {}, first: true };\n    pending.add(id); timers.add(timer);\n    const forget = () => { if (timer.first) pending.delete(id); timers.delete(timer); };",`    const timer: Timer = { id, cancel: () => {}, first: true, delivering: false };
    pending.add(id); timers.add(timer);
    const group = byId.get(id) ?? new Set<Timer>(); group.add(timer); byId.set(id, group);
    const forget = () => { if (timer.first) pending.delete(id); timers.delete(timer); group.delete(timer); if (group.size === 0) byId.delete(id); };`);
 s=one(s,"        let delivery: Promise<void>;","        timer.delivering = true;\n        let delivery: Promise<void>;");
 s=one(s,"          if (!timers.has(timer)) return;\n          if (repeat && !disposed && live())", "          if (!timers.has(timer)) return;\n          timer.delivering = false;\n          if (repeat && !disposed && live())");
 s=one(s,"  const dispose = (): void => { disposed = true; for (const timer of timers) timer.cancel(); timers.clear(); pending.clear(); };\n  return { arm, dispose, pending: () => timers.size };",`  const tryArm = (input: { id: bigint; afterMs: number; repeat: boolean }): { kind: "armed" | "refused" } => {
    try { arm(input); return { kind: "armed" }; } catch { return { kind: "refused" }; }
  };
  const cancel = (id: bigint): "cancelled" | "missing" | "delivering" | "ambiguous" | "retired" | "failed" => {
    if (disposed || !live()) return "retired";
    const group = byId.get(id);
    if (!group || group.size === 0) return "missing";
    if (group.size !== 1) return "ambiguous";
    const timer = group.values().next().value!;
    if (timer.delivering) return "delivering";
    try { timer.cancel(); } catch { return "failed"; }
    if (timer.first) pending.delete(id);
    timers.delete(timer); group.delete(timer); byId.delete(id);
    return "cancelled";
  };
  const dispose = (): void => { disposed = true; for (const timer of timers) timer.cancel(); timers.clear(); byId.clear(); pending.clear(); };
  return { arm, tryArm, cancel, dispose, pending: () => timers.size };`);
 return new Map([[pin.path,{before,after:s}]])
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
