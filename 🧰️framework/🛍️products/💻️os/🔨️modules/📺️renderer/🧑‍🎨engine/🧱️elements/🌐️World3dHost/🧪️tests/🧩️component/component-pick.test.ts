import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Points, PointsMaterial, Raycaster, Vector2, Vector3 } from "three";
import { world3dComponentOccluded, world3dPickThresholdWorld } from "../../🔗️instance-selection/🟦️.ts";
import { WORLD3D_TOOL_PICK_TOLERANCE_PX } from "../../🎯️tool-pick/🟦️.ts";

const height = 900;
const width = 1600;

test("a vertex is picked within the same screen distance at every zoom, as three projects it", () => {
    for (const distance of [3, 30, 300]) {
        const camera = new PerspectiveCamera(45, width / height, 0.1, 1000);
        camera.position.set(0, 0, distance);
        camera.updateMatrixWorld(true);
        const geometry = new BufferGeometry();
        geometry.setAttribute("position", new Float32BufferAttribute([0, 0, 0], 3));
        const points = new Points(geometry, new PointsMaterial());
        const raycaster = new Raycaster();
        raycaster.params.Points = { threshold: world3dPickThresholdWorld(WORLD3D_TOOL_PICK_TOLERANCE_PX.vertex, camera, distance, height) };
        const pickedAt = (pixels: number) => {
            raycaster.setFromCamera(new Vector2((pixels / width) * 2, 0), camera);
            return raycaster.intersectObject(points).length > 0;
        };
        expect(pickedAt(WORLD3D_TOOL_PICK_TOLERANCE_PX.vertex - 1)).toBe(true);
        expect(pickedAt(WORLD3D_TOOL_PICK_TOLERANCE_PX.vertex + 1)).toBe(false);
        const edge = world3dPickThresholdWorld(1, camera, distance, height);
        expect(new Vector3(edge, 0, 0).project(camera).x * (width / 2)).toBeCloseTo(1, 6);
        geometry.dispose();
    }
});

test("a surface in front hides a vertex behind it, the surface the vertex lies on does not", () => {
    const surface = new Mesh(new PlaneGeometry(2, 2), new MeshBasicMaterial());
    surface.userData = { world3dSolid: true };
    surface.updateMatrixWorld(true);
    const hits = new Raycaster(new Vector3(0, 0, 10), new Vector3(0, 0, -1)).intersectObject(surface);
    expect(world3dComponentOccluded(hits, 12)).toBe(true);
    expect(world3dComponentOccluded(hits, 10)).toBe(false);
    expect(world3dComponentOccluded(hits, 8)).toBe(false);
    surface.userData = {};
    expect(world3dComponentOccluded(hits, 12)).toBe(false);
    surface.geometry.dispose();
});
