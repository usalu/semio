/** 🎥️ Actual Three Box3 oracle for the neutral retained World3d camera-framing fixture. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Box3, BufferGeometry, EdgesGeometry, Float32BufferAttribute, Group, LineBasicMaterial, LineSegments, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, Quaternion, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import { frameWorldProjectionPose, worldSceneContentBounds } from "@semio-tech/infinite-world-r3f";
import { fitCameraFromBounds, parseCameraState, world3dAutoFitKey, world3dAutoFitOwed, world3dAutoFitRigKey, world3dBoundsRadius } from "../../🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
import { world3dCameraFramingFixtureUrl } from "@semio-tech/ui/testing/fixtures";
import rigSwap from "./🎥️rig-swap.json" with { type: "json" };

const suiteRoot = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(suiteRoot, "../../../../../../../..");
const fixture = JSON.parse(readFileSync(world3dCameraFramingFixtureUrl, "utf8")) as any;
const closeArray = (actual: readonly number[], expected: readonly number[], precision = 5) => actual.forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, precision));

type FixtureCamera = { position: [number, number, number]; target: [number, number, number]; up: [number, number, number]; fov: number; zoom: number; projection: unknown };

function actualThreeBounds(): Box3 {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.mesh.data.positions, 3));
  geometry.setIndex(fixture.mesh.data.indices);
  const group = new Group();
  for (const record of fixture.instances) {
    const instance = new Group();
    const mesh = new Mesh(geometry, new MeshBasicMaterial());
    const outline = new LineSegments(new EdgesGeometry(geometry), new LineBasicMaterial());
    outline.scale.setScalar(fixture.renderedOutlineScale);
    mesh.add(outline);
    instance.position.fromArray(record.position);
    instance.quaternion.copy(new Quaternion(...(record.rotation as [number, number, number, number])));
    instance.scale.fromArray(record.scale);
    instance.add(mesh);
    group.add(instance);
  }
  group.updateMatrixWorld(true);
  return new Box3().setFromObject(group);
}

function framed(camera: FixtureCamera, projectionFrame: "content" | "preserveCamera" = fixture.framePolicies.delivered) {
  const bounds = actualThreeBounds();
  const center = bounds.getCenter(new Vector3()).toArray() as [number, number, number];
  const radius = world3dBoundsRadius(bounds.min.toArray(), bounds.max.toArray());
  const projection = camera.projection as string | { mode?: { kind?: string } };
  const parallel = projection === "orthographic" || (typeof projection === "object" && projection.mode?.kind === "orthographic");
  const sceneCamera = parallel ? new OrthographicCamera() : new PerspectiveCamera(camera.fov, fixture.viewport[0] / fixture.viewport[1]);
  const aspect = "aspect" in sceneCamera ? sceneCamera.aspect : 1;
  return fitCameraFromBounds(center, radius, { ...camera, projection: parallel ? "orthographic" : "perspective", explicitProjection: camera.projection !== undefined, projectionFrame }, fixture.fit.padding, aspect, { width: fixture.viewport[0], height: fixture.viewport[1] });
}

describe("🎥️ world3d current React camera framing", () => {
  it("measures transformed resident meshes with actual Three Box3", () => {
    expect(fixture.framePolicies).toEqual({ delivered: "preserveCamera", delayedContent: "content" });
    const bounds = actualThreeBounds();
    closeArray(bounds.min.toArray(), fixture.expect.boundsMin);
    closeArray(bounds.max.toArray(), fixture.expect.boundsMax);
    closeArray(bounds.getCenter(new Vector3()).toArray(), fixture.expect.center);
    expect(world3dBoundsRadius(bounds.min.toArray(), bounds.max.toArray())).toBeCloseTo(fixture.expect.radius, 6);
  });

  it("frames delivered, three-point-template, and orthographic cameras and zooms the preserved parallel camera to the viewport", () => {
    const perspective = framed(fixture.cameras.perspective);
    const threePoint = framed(fixture.cameras.perspectiveThreePoint);
    const top = framed(fixture.cameras.orthographicTop);
    closeArray(perspective.position, fixture.expect.perspective.position);
    closeArray(perspective.target, fixture.expect.perspective.target);
    closeArray(threePoint.position, fixture.expect.perspectiveThreePoint.position);
    closeArray(threePoint.target, fixture.expect.perspectiveThreePoint.target);
    closeArray(top.position, fixture.expect.orthographicTop.position);
    closeArray(top.target, fixture.expect.orthographicTop.target);
    expect(top.zoom).toBeCloseTo(fixture.expect.orthographicTop.zoom, 6);
    expect(perspective.zoom).toBe(fixture.expect.perspective.zoom);
    expect(Math.hypot(...top.position.map((value, axis) => value - top.target[axis]!))).toBeCloseTo(fixture.expect.orthographicTop.distance, 5);
  });

  it("reframes a Top projection when raw instances arrive before loaded-mesh auto-fit", () => {
    const rawBounds = worldSceneContentBounds(fixture.instances);
    expect(rawBounds).not.toBeNull();
    const contentPose = frameWorldProjectionPose(fixture.cameras.orthographicTop.projection, rawBounds!, {
      viewportWidth: fixture.viewport[0],
      viewportHeight: fixture.viewport[1],
    });
    const loaded = framed({ ...fixture.cameras.orthographicTop, ...contentPose }, fixture.framePolicies.delayedContent);
    closeArray(loaded.position, fixture.expect.orthographicTopAfterRawContent.position);
    closeArray(loaded.target, fixture.expect.orthographicTopAfterRawContent.target);
    expect(loaded.zoom).toBeCloseTo(fixture.expect.orthographicTopAfterRawContent.zoom, 6);
  });

  it("keys ownership by revision and external camera seed, and never re-arms for mesh roster churn", () => {
    const seed = JSON.stringify(fixture.cameras.perspective);
    const key = world3dAutoFitKey(fixture.fit.revision, seed, null);
    expect(world3dAutoFitOwed("", key, false)).toBe(true);
    expect(world3dAutoFitOwed(key, key, false)).toBe(false);
    expect(world3dAutoFitOwed("", key, true)).toBe(false);
    expect(world3dAutoFitKey(fixture.fit.revision, seed, null)).toBe(key);
    expect(world3dAutoFitKey(fixture.fit.revision + 1, seed, null)).not.toBe(key);
    expect(world3dAutoFitKey(fixture.fit.revision, JSON.stringify(fixture.cameras.orthographicTop), null)).not.toBe(key);
  });

  it("zooms a parallel camera to the viewport only when no projection pane owns its zoom", () => {
    const [width, height] = [800, 400];
    const record = { position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: { mode: { kind: "orthographic" }, orientation: { type: "free" } } };
    const preserved = parseCameraState(JSON.stringify({ ...record, projectionFrame: "preserveCamera" }));
    const fitted = fitCameraFromBounds([1, 2, 3], 5, preserved, 1.25, 1, { width, height });
    const oracle = new OrthographicCamera(width / -2, width / 2, height / 2, height / -2, 0.1, 1000);
    oracle.up.set(0, 1, 0);
    oracle.position.fromArray(fitted.position);
    oracle.lookAt(new Vector3(...fitted.target));
    oracle.zoom = fitted.zoom;
    oracle.updateProjectionMatrix();
    oracle.updateMatrixWorld(true);
    const edge = new Vector3(1, 2 + 5, 3).project(oracle);
    expect(edge.y).toBeCloseTo(1 / 1.25, 6);
    expect(new Vector3(1 + 5, 2, 3).project(oracle).x).toBeCloseTo((5 * fitted.zoom) / (width / 2), 6);
    expect(fitCameraFromBounds([1, 2, 3], 5, parseCameraState(JSON.stringify(record)), 1.25, 1, { width, height }).zoom).toBe(1);
  });
});

describe("world3d auto-fit across a camera swap", () => {
  it("frames again on the rig camera that replaces the canvas default, and never a moved one", () => {
    let applied = "";
    for (const frame of rigSwap.frames) {
      const next = world3dAutoFitRigKey(frame.key, { uuid: frame.camera });
      const framed = world3dAutoFitOwed(applied, next, frame.userMoved);
      expect(framed).toBe(frame.framed);
      if (framed) applied = next;
    }
  });
});
