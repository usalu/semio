// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { BoxGeometry, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Scene, Vector2 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import publication from "./stationary-hover-publication.json";
import { WorldStationaryHoverV1 } from "../../👇️hover-and-placement/🖱️stationary-hover/🟦️.tsx";

const renderer = vi.hoisted(() => ({ frame: null as null | ((state: any) => void), invalidate: vi.fn() }));
vi.mock("../../🎨️mesh-render/🟦️.tsx", () => ({
  useFrame: (frame: (state: any) => void) => { renderer.frame = frame; },
  useThree: (select: (state: any) => unknown) => select({ invalidate: renderer.invalidate }),
}));
afterEach(cleanup);

it("refreshes the committed scene under the pointer without another input event", () => {
  const scene = new Scene();
  const camera = new PerspectiveCamera(50, 1, 0.1, 100);
  camera.position.z = 5;
  const mesh = new Mesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial());
  mesh.position.x = 2;
  scene.add(mesh);
  const raycaster = new Raycaster();
  const hits: boolean[] = [];
  const update = vi.fn(() => {
    raycaster.setFromCamera(new Vector2(), camera);
    hits.push(raycaster.intersectObject(mesh).length > 0);
  });
  const state = { scene, camera, events: { update } };
  const pointer = { current: true };
  const view = render(<WorldStationaryHoverV1 revision={1} pointer={pointer} />);
  act(() => renderer.frame!(state));
  expect(update).not.toHaveBeenCalled();
  mesh.position.x = 0;
  view.rerender(<WorldStationaryHoverV1 revision={2} pointer={pointer} />);
  act(() => { renderer.frame!(state); renderer.frame!(state); });
  expect(hits).toEqual([true]);
  mesh.position.x = 2;
  view.rerender(<WorldStationaryHoverV1 revision={3} pointer={pointer} />);
  act(() => renderer.frame!(state));
  expect(hits).toEqual([true, false]);
  pointer.current = false;
  view.rerender(<WorldStationaryHoverV1 revision={4} pointer={pointer} />);
  act(() => renderer.frame!(state));
  expect(update).toHaveBeenCalledTimes(2);
  mesh.geometry.dispose();
  mesh.material.dispose();
});

it("refreshes a stationary canvas hit when a delayed visual is published within the same scene revision", () => {
  const scene = new Scene(), camera = new PerspectiveCamera(50, 1, 0.1, 100);
  camera.position.z = 5;
  const mesh = new Mesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial());
  mesh.position.x = publication.before; scene.add(mesh);
  const raycaster = new Raycaster(), hits: boolean[] = [];
  const state = { scene, camera, events: { update: () => {
    raycaster.setFromCamera(new Vector2(), camera);
    hits.push(raycaster.intersectObject(mesh).length > 0);
  } } };
  const pointer = { current: true }, oldVisuals = new Map(), newVisuals = new Map();
  const view = render(<WorldStationaryHoverV1 revision={publication.oldRevision} visuals={oldVisuals} pointer={pointer} />);
  view.rerender(<WorldStationaryHoverV1 revision={publication.newRevision} visuals={oldVisuals} pointer={pointer} />);
  act(() => renderer.frame!(state));
  expect(hits).toEqual([false]);
  mesh.position.x = publication.after;
  view.rerender(<WorldStationaryHoverV1 revision={publication.newRevision} visuals={newVisuals} pointer={pointer} />);
  act(() => renderer.frame!(state));
  expect(hits).toEqual([false, true]);
  mesh.geometry.dispose(); mesh.material.dispose();
});
