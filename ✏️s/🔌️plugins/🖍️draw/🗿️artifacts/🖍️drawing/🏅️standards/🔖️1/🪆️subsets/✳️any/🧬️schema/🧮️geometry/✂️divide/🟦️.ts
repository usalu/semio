/** ✂️ Pathfinder divide, trim, merge and crop as a resumable plan, one Boolean per turn so progress shows and work can stop; twin of the Rust module. */
import type { Rings } from "../🧩️face-picking/🟦️.ts";

export type Mode = "divide" | "trim" | "merge" | "crop";
export type Operation = "intersect" | "subtract" | "unite";
/** 📮️ One Boolean the caller must answer with even-odd rings. */
export type Request = { readonly operation: Operation; readonly first: Rings; readonly second: Rings };
/** 🧩️ A result region with the shapes it comes from, bottom first; the last one styles it. */
export type Face = { readonly region: Rings; readonly members: readonly number[] };

export const FACE_CAPACITY = 256;
const AREA_TOLERANCE = 1e-9;

type Step = "clip" | "shared" | "outside" | "rest" | "trim" | "unite" | "done" | "full";

const area = (ring: Rings[number]): number => ring.reduce((sum, a, at) => { const b = ring[(at + 1) % ring.length]!; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2;
const finite = (rings: Rings): Rings => rings.map((ring) => ring.filter((point) => point.every(Number.isFinite)));
const blank = (rings: Rings): boolean => !rings.some((ring) => Math.abs(area(ring)) > AREA_TOLERANCE);
const bounds = (rings: Rings): readonly number[] => rings.flat().reduce((all, point) => [Math.min(all[0]!, point[0]), Math.min(all[1]!, point[1]), Math.max(all[2]!, point[0]), Math.max(all[3]!, point[1])], [Infinity, Infinity, -Infinity, -Infinity]);

function trivial({ operation, first, second }: Request): Rings | null {
  const none = blank(first), other = blank(second), a = bounds(first), b = bounds(second);
  if (!(none || other || a[2]! < b[0]! || b[2]! < a[0]! || a[3]! < b[1]! || b[3]! < a[1]!)) return null;
  if (operation === "intersect") return [];
  if (operation === "subtract") return none ? [] : first;
  return none ? second : other ? first : [...first, ...second];
}

/** 🗺️ The resumable plan over shapes given bottom first. */
export class Plan {
  private readonly mode: Mode;
  private readonly shapes: Rings[];
  private readonly cutter: Rings;
  private readonly keys: readonly (string | null)[];
  private readonly capacity: number;
  private step: Step = "done";
  private index = 0;
  private at = 0;
  private list: Face[] = [];
  private next: Face[] = [];
  private rest: Rings = [];

  /** 🚀️ Starts a plan; `keys` name each shape's paint for merge, `null` or a missing entry never unites. */
  constructor(mode: Mode, shapes: readonly Rings[], keys: readonly (string | null)[] = [], capacity = FACE_CAPACITY) {
    this.mode = mode;
    this.shapes = shapes.map(finite);
    this.cutter = mode === "crop" ? (this.shapes.pop() ?? []) : [];
    this.keys = keys;
    this.capacity = capacity;
    this.begin(mode === "divide" ? "shared" : mode === "crop" ? "clip" : "trim");
    this.settle();
  }

  /** 📮️ The Boolean needed next, `null` once finished; repeats until `accept`. */
  request(): Request | null {
    for (;;) {
      const pending = this.operands(), answer = pending && trivial(pending);
      if (!answer) return pending;
      this.apply(answer);
    }
  }

  /** 📬️ Takes the answer to the pending request. */
  accept(region: Rings): void {
    if (this.operands()) this.apply(finite(region));
  }

  /** 📊️ Finished and total work units; the total is fixed per plan. */
  progress(): { done: number; total: number } {
    const count = this.shapes.length, total = this.mode === "merge" || this.mode === "crop" ? count * 2 : count;
    if (this.step === "done" || this.step === "full") return { done: total, total };
    if (this.step === "unite") return { done: Math.max(0, count * 2 - 1 - Math.min(this.at, count)), total };
    return { done: this.step === "trim" && this.mode === "crop" ? count + this.index : this.index, total };
  }

  /** 🏁️ The result once no request is left; `null` while running or above the capacity. */
  faces(): readonly Face[] | null {
    return this.step === "done" ? this.list : null;
  }

  /** 🚧️ Whether the plan stopped because it would exceed its face capacity. */
  full(): boolean {
    return this.step === "full";
  }

  private partner(): number {
    const key = (face: Face): string | null => this.keys[face.members.at(-1)!] ?? null;
    const face = this.list[this.at], own = face ? key(face) : null;
    if (own === null) return -1;
    for (let at = this.at - 1; at >= 0; at -= 1) if (key(this.list[at]!) === own) return at;
    return -1;
  }

  private operands(): Request | null {
    const request = (operation: Operation, first: Rings, second: Rings): Request => ({ operation, first, second });
    switch (this.step) {
      case "clip": return request("intersect", this.shapes[this.index]!, this.cutter);
      case "shared": return request("intersect", this.list[this.at]!.region, this.shapes[this.index]!);
      case "outside": return request("subtract", this.list[this.at]!.region, this.shapes[this.index]!);
      case "rest": return request("subtract", this.rest, this.list[this.at]!.region);
      case "trim": return request("subtract", this.rest, this.shapes[this.at]!);
      case "unite": {
        const partner = this.partner();
        return partner < 0 ? null : request("unite", this.list[this.at]!.region, this.list[partner]!.region);
      }
      default: return null;
    }
  }

  private apply(answer: Rings): void {
    if (this.step === "clip") {
      this.shapes[this.index] = answer;
      this.index += 1;
    } else if (this.step === "shared") {
      const face = this.list[this.at]!;
      if (blank(answer)) {
        this.next.push(face);
        this.at += 1;
      } else {
        this.next.push({ region: answer, members: [...face.members, this.index] });
        this.step = "outside";
      }
    } else if (this.step === "outside") {
      if (!blank(answer)) this.next.push({ region: answer, members: this.list[this.at]!.members });
      this.step = "rest";
    } else if (this.step === "rest") {
      this.rest = answer;
      this.at += 1;
      this.step = "shared";
    } else if (this.step === "trim") {
      this.rest = answer;
      this.at += 1;
    } else if (this.step === "unite") {
      const [lower] = this.list.splice(this.partner(), 1);
      this.at -= 1;
      this.list[this.at] = { region: answer, members: [...lower!.members, ...this.list[this.at]!.members] };
    }
    this.settle();
  }

  private begin(step: Step): void {
    this.step = step;
    this.index = 0;
    this.at = step === "trim" ? 1 : 0;
    this.rest = this.shapes[0] ?? [];
  }

  private keep(length: number): void {
    if (length <= this.capacity) return;
    this.step = "full";
    this.list = [];
    this.next = [];
  }

  private settle(): void {
    for (;;) {
      const count = this.shapes.length;
      if (this.step === "clip" && this.index === count) this.begin("trim");
      else if (this.step === "shared" && this.index === count) this.step = "done";
      else if (this.step === "shared" && this.at === this.list.length) {
        if (!blank(this.rest)) this.next.push({ region: this.rest, members: [this.index] });
        this.list = this.next;
        this.next = [];
        this.index += 1;
        this.at = 0;
        this.rest = this.shapes[this.index] ?? [];
        this.keep(this.list.length);
      } else if (this.step === "trim" && this.index === count) {
        this.list = this.next;
        this.next = [];
        this.step = this.mode === "merge" ? "unite" : "done";
        this.at = Math.max(0, this.list.length - 1);
      } else if (this.step === "trim" && (this.at === count || blank(this.rest))) {
        if (!blank(this.rest)) this.next.push({ region: this.rest, members: [this.index] });
        this.index += 1;
        this.at = this.index + 1;
        this.rest = this.shapes[this.index] ?? [];
        this.keep(this.next.length);
      } else if (this.step === "unite" && this.at === 0) this.step = "done";
      else if (this.step === "unite" && this.partner() < 0) this.at -= 1;
      else return;
    }
  }
}
