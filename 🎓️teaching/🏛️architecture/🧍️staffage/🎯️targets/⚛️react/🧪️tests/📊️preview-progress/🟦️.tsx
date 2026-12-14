/** 📊️ Progress and cancellation of drawing previews: the count of drawn against waiting previews, the cancel that holds them and the retry that resumes them.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🖼️previews/📊️progress/🟦️.ts — `PreviewProgress`
 */
import { describe, expect, it, vi } from "vitest";
import { PreviewProgress } from "../../🔨️modules/🖼️previews/📊️progress/🟦️.ts";

const target = () => ({ hold: vi.fn(), resume: vi.fn() });

describe("preview progress", () => {
  it("counts drawn previews and restarts after a finished batch", () => {
    const progress = new PreviewProgress();
    const marks = [target(), target(), target()].map((entry) => progress.track(entry));
    expect(progress.state).toEqual({ done: 0, total: 3, held: false });
    marks[0]!.drawn();
    marks[1]!.drawn();
    expect(progress.state).toEqual({ done: 2, total: 3, held: false });
    marks[2]!.drawn();
    expect(progress.state.done).toBe(3);
    expect(progress.waiting).toBe(0);
    progress.track(target());
    expect(progress.state).toEqual({ done: 0, total: 1, held: false });
  });

  it("does not count a preview that leaves before it is drawn", () => {
    const progress = new PreviewProgress();
    const marks = [target(), target(), target()].map((entry) => progress.track(entry));
    marks[1]!.stop();
    expect(progress.state).toEqual({ done: 0, total: 2, held: false });
    marks[1]!.stop();
    expect(progress.state.total).toBe(2);
  });

  it("holds waiting previews on cancel and resumes them on retry", () => {
    const progress = new PreviewProgress();
    const [a, b, c] = [target(), target(), target()];
    const marks = [a, b, c].map((entry) => progress.track(entry));
    marks[0]!.drawn();
    progress.cancel();
    expect(progress.state.held).toBe(true);
    expect(a.hold).not.toHaveBeenCalled();
    expect(b.hold).toHaveBeenCalledOnce();
    expect(c.hold).toHaveBeenCalledOnce();
    const late = target();
    progress.track(late);
    expect(late.hold).toHaveBeenCalledOnce();
    progress.retry();
    expect(progress.state.held).toBe(false);
    expect(b.resume).toHaveBeenCalledOnce();
    expect(c.resume).toHaveBeenCalledOnce();
    expect(late.resume).toHaveBeenCalledOnce();
    expect(a.resume).not.toHaveBeenCalled();
  });

  it("notifies subscribers with a new snapshot on every change only", () => {
    const progress = new PreviewProgress();
    const seen = vi.fn();
    const off = progress.subscribe(seen);
    const before = progress.state;
    const mark = progress.track(target());
    expect(seen).toHaveBeenCalledTimes(1);
    expect(progress.state).not.toBe(before);
    const during = progress.state;
    expect(progress.state).toBe(during);
    mark.drawn();
    mark.drawn();
    expect(seen).toHaveBeenCalledTimes(2);
    off();
    progress.track(target());
    expect(seen).toHaveBeenCalledTimes(2);
  });
});
