/** 📮️ Which sent edits the host still knows whole, so that one the guest lists as `failed`, or whose dispatch was turned down,
 * is sent once more under the same press id, and how many strokes are lost for good. Twin of the paint crate's `✍️gesture/📮️resend`.
 *
 * @see `📌️held-previews`
 */
import type { PressLedger } from "../📌️held-previews/🟦️.ts";
import { STROKE_POINT_CAP } from "../⌨️keyboard/🟦️.ts";

export type EditStyle = (action: string) => string;

export type Edit = Readonly<{ action: string; args: Readonly<Record<string, unknown>> }>;

const REMEMBERED_EDITS = 64;

type Sent = { press: string; action: string; args: Record<string, unknown>; style: string; whole: boolean; resent: "no" | "queued" | "yes" };

const pointsOf = (args: Readonly<Record<string, unknown>>, axis: "xs" | "ys") => (args[axis] as readonly number[] | undefined) ?? [];
export const pressOf = (args: Readonly<Record<string, unknown>>) => args.press as string | undefined;

export class Resends {
  private kept: Sent[] = [];
  private queued: Edit[] = [];
  private session?: string;

  /** 📤️ Remembers a dispatched edit, joining the ticks and the commit of a streamed stroke into one whole stroke. `style` is
   * the session style it was painted with, which the edit does not carry. */
  sent({ action, args }: Edit, style: string): void {
    const press = pressOf(args), phase = args.phase as string | undefined;
    if (press === undefined) return;
    const known = this.kept.find((sent) => sent.press === press);
    if (phase === "abort") { this.forget(press); return; }
    if (known && phase === undefined) { if (known.resent === "queued") known.resent = "yes"; return; }
    if (known) {
      known.whole &&= pointsOf(known.args, "xs").length + pointsOf(args, "xs").length <= STROKE_POINT_CAP;
      if (known.whole) known.args = { ...known.args, xs: [...pointsOf(known.args, "xs"), ...pointsOf(args, "xs")], ys: [...pointsOf(known.args, "ys"), ...pointsOf(args, "ys")] };
      if (phase === "commit") delete known.args.phase;
      return;
    }
    const whole = phase !== "commit", kept = { ...args };
    if (phase === "commit") delete kept.phase;
    this.kept.push({ press, action, args: kept, style, whole, resent: "no" });
    if (this.kept.length > REMEMBERED_EDITS) this.kept.shift();
  }

  /** 🔄️ Notes the guest session of a publication; another one than before forgets every edit. */
  restarted(session: string | undefined): void {
    if (session === undefined) return;
    if (this.session !== undefined && this.session !== session) { this.kept = []; this.queued = []; }
    this.session = session;
  }

  /** 🧾️ Takes what a publication says about the sent presses: queues each newly `failed` one that can be sent again as it
   * was, and answers those that cannot, which are lost, with how many strokes this publication lost. */
  observe(presses: Readonly<Record<string, PressLedger>>, style: EditStyle): { gone: string[]; lost: number } {
    const gone: string[] = [];
    let lost = 0;
    for (const ledger of Object.values(presses)) {
      for (const press of ledger.failed ?? []) {
        const sent = this.kept.find((entry) => entry.press === press && entry.resent === "no");
        if (sent && this.again(sent, style)) { gone.push(press); lost++; }
      }
      for (const press of ledger.refused ?? []) if (this.forget(press)) lost++;
      for (const press of [...(ledger.applied ?? []), ...(ledger.withdrawn ?? [])]) this.forget(press);
    }
    return { gone, lost };
  }

  /** 📵️ Takes a turned down dispatch of `press`: the first one queues it again, one of the second dispatch loses it. `true`
   * when it is lost, which a press that is no longer remembered also is. */
  rejected(press: string, style: EditStyle): boolean {
    const sent = this.kept.find((entry) => entry.press === press);
    if (!sent) return true;
    if (sent.resent === "no") return this.again(sent, style);
    if (sent.resent === "queued") return false;
    this.forget(press);
    return true;
  }

  /** 🚫️ What a refused dispatch of `press` means: `unconfirmed` may still have been applied and waits for the publication,
   * `resend` was queued once more, `lost` is to be told, `gone` ends quietly because it was cancelled. */
  refused(press: string, outcome: Readonly<{ reason?: string; retryable?: boolean; detail?: string }>, style: EditStyle): "unconfirmed" | "resend" | "lost" | "gone" {
    if (outcome.reason === "completion-unconfirmed") return "unconfirmed";
    if (outcome.detail === "interactive-job.cancelled") { this.forget(press); return "gone"; }
    if (outcome.retryable === true) return this.rejected(press, style) ? "lost" : "resend";
    this.forget(press);
    return "lost";
  }

  /** 📮️ Queues an edit once more as it was; `true` when that cannot be done, and it is forgotten. */
  private again(sent: Sent, style: EditStyle): boolean {
    if (sent.whole && sent.args.phase === undefined && sent.style === style(sent.action)) {
      sent.resent = "queued";
      this.queued.push({ action: sent.action, args: sent.args });
      return false;
    }
    this.forget(sent.press);
    return true;
  }

  /** 🧯️ Forgets a press that ended; `true` when it had been sent again. */
  forget(press: string): boolean {
    const at = this.kept.findIndex((sent) => sent.press === press);
    return at >= 0 && this.kept.splice(at, 1)[0]!.resent !== "no";
  }

  /** 📬️ Takes the edits waiting to be sent again, which goes only while no stroke is in flight. */
  take(): Edit[] {
    return this.queued.splice(0);
  }
}
