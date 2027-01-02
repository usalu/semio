// @vitest-environment jsdom
import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { computeAccessibleName, getRole } from "dom-accessibility-api";
import { createWorldMeshLoading } from "../🟦️.ts";
import { WorldMeshAsset, WorldMeshLoadingContext, WorldMeshLoadingPane } from "../🟦️.tsx";
import fixture from "./🔣️resume.json";
import { createWorldMeshOpeningV1, useWorldMeshOpeningV1, WorldMeshOpeningHandoverV1 } from "../🛫️opening/🟦️.ts";
import openingFixture from "../../🧪️tests/🧫️fixtures/🛫️mesh-opening.json";

afterEach(cleanup);

it("reacquires the source before rendering a resumed mesh", () => {
  const { url, expectedReaders } = fixture;
  const loading = createWorldMeshLoading();
  const observations: number[] = [];
  let readers = 0;
  const pending = new Promise<never>(() => {});
  const openSource = () => undefined;
  const retainSource = () => {
    readers += 1;
    return () => { readers -= 1; };
  };
  function PendingGeometry(): never {
    observations.push(readers);
    throw pending;
  }
  const view = render(<WorldMeshLoadingContext.Provider value={loading}>
    <WorldMeshAsset url={url} resetCache={() => {}} openSource={openSource} retainSource={retainSource} canCancelSource={() => true}>
      <PendingGeometry />
    </WorldMeshAsset>
    <WorldMeshLoadingPane loading={loading} locale="en" />
  </WorldMeshLoadingContext.Provider>);
  expect(observations.length).toBeGreaterThan(0);
  expect(new Set(observations)).toEqual(new Set([expectedReaders]));
  fireEvent.click(view.getByRole("button", { name: "Cancel mesh loading" }));
  expect(readers).toBe(0);
  observations.length = 0;
  fireEvent.click(view.getByRole("button", { name: "Resume mesh loading" }));
  expect(observations.length).toBeGreaterThan(0);
  expect(new Set(observations)).toEqual(new Set([expectedReaders]));
  view.unmount();
  expect(readers).toBe(0);
});



for (const locale of fixture.locales) it(`keeps keyboard focus on mesh recovery in ${locale.id}`, () => {
  const loading = createWorldMeshLoading();
  const pending = new Promise<never>(() => {});
  function PendingGeometry(): never { throw pending; }
  const view = render(<WorldMeshLoadingContext.Provider value={loading}>
    <WorldMeshAsset url={fixture.url} resetCache={() => {}} canCancelSource={() => true}><PendingGeometry /></WorldMeshAsset>
    <WorldMeshLoadingPane loading={loading} locale={locale.id} />
  </WorldMeshLoadingContext.Provider>);
  const cancel = view.getByRole("button", { name: locale.cancel });
  cancel.focus();
  expect(document.activeElement).toBe(cancel);
  fireEvent.click(cancel);
  const resume = view.getByRole("button", { name: locale.resume });
  expect(getRole(resume)).toBe("button");
  expect(computeAccessibleName(resume)).toBe(locale.resume);
  expect(document.activeElement).toBe(resume);
  fireEvent.click(resume);
  const resumedCancel = view.getByRole("button", { name: locale.cancel });
  expect(computeAccessibleName(resumedCancel)).toBe(locale.cancel);
  expect(document.activeElement).toBe(resumedCancel);
});


it("does not steal unrelated focus when cancellation was not focused", () => {
  const loading = createWorldMeshLoading();
  const pending = new Promise<never>(() => {});
  function PendingGeometry(): never { throw pending; }
  const view = render(<WorldMeshLoadingContext.Provider value={loading}>
    <button>Elsewhere</button>
    <WorldMeshAsset url={fixture.url} resetCache={() => {}} canCancelSource={() => true}><PendingGeometry /></WorldMeshAsset>
    <WorldMeshLoadingPane loading={loading} locale="en" />
  </WorldMeshLoadingContext.Provider>);
  const elsewhere = view.getByRole("button", { name: "Elsewhere" });
  elsewhere.focus();
  fireEvent.click(view.getByRole("button", { name: fixture.locales[0]!.cancel }));
  expect(view.getByRole("button", { name: fixture.locales[0]!.resume })).toBeTruthy();
  expect(document.activeElement).toBe(elsewhere);
});


it("does not reclaim focus if it moved during delayed cancellation", () => {
  const loading = createWorldMeshLoading();
  const leave = loading.enter(fixture.url, "pending");
  const retire = loading.offerAction("cancel", () => {});
  const view = render(<><button>Elsewhere</button><WorldMeshLoadingPane loading={loading} locale="en" /></>);
  const cancel = view.getByRole("button", { name: fixture.locales[0]!.cancel });
  const elsewhere = view.getByRole("button", { name: "Elsewhere" });
  cancel.focus();
  fireEvent.click(cancel);
  elsewhere.focus();
  act(() => { leave(); loading.enter(fixture.url, "cancelled"); retire(); });
  expect(view.getByRole("button", { name: fixture.locales[0]!.resume })).toBeTruthy();
  expect(document.activeElement).toBe(elsewhere);
});


it("does not reclaim focus if it moved during delayed resume", () => {
  const loading = createWorldMeshLoading();
  const leave = loading.enter(fixture.url, "cancelled");
  const retire = loading.offerAction("resume", () => {});
  const view = render(<><button>Elsewhere</button><WorldMeshLoadingPane loading={loading} locale="en" /></>);
  const resume = view.getByRole("button", { name: fixture.locales[0]!.resume });
  const elsewhere = view.getByRole("button", { name: "Elsewhere" });
  resume.focus();
  fireEvent.click(resume);
  elsewhere.focus();
  act(() => { leave(); loading.enter(fixture.url, "pending"); loading.offerAction("cancel", () => {}); retire(); });
  expect(view.getByRole("button", { name: fixture.locales[0]!.cancel })).toBeTruthy();
  expect(document.activeElement).toBe(elsewhere);
});

it.each(openingFixture.handover)("keeps a paused mesh paused through the canvas handover ($locale)", async (law) => {
  const { source } = openingFixture.pause;
  const loading = createWorldMeshLoading();
  const attempts: { ready: PromiseWithResolvers<void>; release: () => void }[] = [];
  const openSource = () => {
    const attempt = { ready: Promise.withResolvers<void>(), release: vi.fn() };
    attempts.push(attempt);
    return { ready: attempt.ready.promise, release: attempt.release };
  };
  const opening = createWorldMeshOpeningV1(loading, openSource);
  const onMounted = () => opening.handover();
  const scene = (mounted: boolean) => (
    <WorldMeshLoadingContext.Provider value={loading}>
      <WorldMeshLoadingPane loading={loading} locale={law.locale} />
      {mounted && <>
        <WorldMeshAsset url={source} resetCache={() => {}} openSource={openSource} canCancelSource={() => true}>
          <div data-testid="mesh-ready" />
        </WorldMeshAsset>
        <WorldMeshOpeningHandoverV1 onMounted={onMounted} />
      </>}
    </WorldMeshLoadingContext.Provider>
  );
  opening.want([source]);
  const view = render(scene(false));

  const cancel = view.getByRole("button", { name: law.cancel });
  cancel.focus();
  fireEvent.click(cancel);
  expect(attempts[0]!.release).toHaveBeenCalledOnce();
  expect(view.getByRole("button", { name: law.resume })).toBe(document.activeElement);
  view.rerender(scene(true));
  expect(attempts).toHaveLength(1);
  expect(view.container.querySelector("[data-testid=mesh-ready]")).toBeNull();

  fireEvent.click(view.getByRole("button", { name: law.resume }));
  expect(attempts).toHaveLength(openingFixture.pause.transfers);
  expect(view.getByRole("progressbar", { name: law.pending })).toBeDefined();
  await act(async () => attempts.at(-1)!.ready.resolve());
  expect(view.container.querySelector("[data-slot=world-mesh-cancelled] button")).toBeNull();
  expect(view.container.querySelector("[data-testid=mesh-ready]")).not.toBeNull();

  view.unmount();
  expect(attempts.at(-1)!.release).toHaveBeenCalledOnce();
});

it("discards a failed opening after that mesh leaves the scene", async () => {
  const { source } = openingFixture.recovery;
  const loading = createWorldMeshLoading();
  const ready = Promise.withResolvers<void>();
  const release = vi.fn();
  const reset = vi.fn();
  const open = vi.fn(() => ({ ready: ready.promise, release }));
  const opening = createWorldMeshOpeningV1(loading, open, reset);
  opening.want([source]);
  opening.want([]);
  await act(async () => ready.reject(new Error("Retired mesh")));
  expect(loading.getSnapshot().failed).toBe(0);
  loading.retryFailed();
  expect(release).toHaveBeenCalledOnce();
  expect(reset).not.toHaveBeenCalled();
  expect(open).toHaveBeenCalledOnce();
});

it.each(openingFixture.failureLabels)("offers retry for a mesh failure before the canvas ($locale)", async (law) => {
  const { source } = openingFixture.recovery;
  const loading = createWorldMeshLoading();
  const attempts: { ready: PromiseWithResolvers<void>; release: () => void }[] = [];
  const reset = vi.fn();
  const opening = createWorldMeshOpeningV1(loading, () => {
    const attempt = { ready: Promise.withResolvers<void>(), release: vi.fn() };
    attempts.push(attempt);
    return { ready: attempt.ready.promise, release: attempt.release };
  }, reset);
  opening.want([source]);
  const view = render(<WorldMeshLoadingPane loading={loading} locale={law.locale} />);
  try {
    await act(async () => attempts[0]!.ready.reject(new Error("Mesh unavailable")));
    expect(view.getByRole("alert").textContent).toBe(law.failed);
    fireEvent.click(view.getByRole("button", { name: law.retry }));
    expect(reset).toHaveBeenCalledExactlyOnceWith(source);
    expect(attempts[0]!.release).toHaveBeenCalledOnce();
    expect(attempts).toHaveLength(openingFixture.recovery.transfers);
    await act(async () => attempts[1]!.ready.resolve());
    expect(view.container.querySelector("[data-failed-meshes='0']")).not.toBeNull();
    expect(view.container.querySelector("[data-pending-meshes='0']")).not.toBeNull();
  } finally { act(() => opening.release()); }
});

it("keeps a paused retained mesh available to resume after the canvas leaves", async () => {
  const { next } = openingFixture.detachment;
  const loading = createWorldMeshLoading();
  const url = next;
  const owned = new Set<object>();
  let transfers = 0;
  let active: { ready: PromiseWithResolvers<void>; owners: Set<object> } | undefined;
  function openSource() {
    if (!active) { transfers++; active = { ready: Promise.withResolvers<void>(), owners: owned }; }
    const token = {};
    owned.add(token);
    const held = active;
    return {
      ready: held.ready.promise,
      release() {
        held.owners.delete(token);
        if (held.owners.size === 0 && active === held) active = undefined;
      },
    };
  }
  const reset = () => {};
  const urls = [url];
  function World({ mounted }: { readonly mounted: boolean }) {
    const handover = useWorldMeshOpeningV1(urls, loading, openSource, reset);
    return <WorldMeshLoadingContext.Provider value={loading}>
      <WorldMeshLoadingPane loading={loading} locale="en" />
      {mounted && <>
        <WorldMeshAsset url={url} resetCache={reset} openSource={openSource} canCancelSource={() => true}><div data-testid="mesh-ready" /></WorldMeshAsset>
        <WorldMeshOpeningHandoverV1 onMounted={handover} />
      </>}
    </WorldMeshLoadingContext.Provider>;
  }
  const view = render(<World mounted={false} />);
  expect(transfers).toBe(1);
  view.rerender(<World mounted />);
  expect(transfers).toBe(1);
  fireEvent.click(view.getByRole("button", { name: "Cancel mesh loading" }));
  expect(owned.size).toBe(0);
  await act(async () => view.rerender(<World mounted={false} />));
  expect(loading.sourcePaused(url)).toBe(true);
  expect(transfers).toBe(1);
  fireEvent.click(view.getByRole("button", { name: "Resume mesh loading" }));
  expect(transfers).toBe(2);
  expect(owned.size).toBe(1);
  await act(async () => view.unmount());
  expect(owned.size).toBe(0);
});
