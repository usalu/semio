/** 🖌️ Draws the brush footprint under the pointer while a texture is painted on a model; see {@link ./🟦️.ts}. */
import { useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { BufferAttribute, BufferGeometry, Group, Vector3 } from "@semio-tech/ui-react";
import { useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { BRUSH_OUTLINE_POINTS, writeBrushOutline, type WorldPaintBrush } from "./🟦️.ts";

/** 🎯️ The hit of a pointer on a textured mesh, as the scene events deliver it. */
export type WorldPaintHit = {
  readonly point: Vector3;
  readonly face?: { readonly a: number; readonly b: number; readonly c: number } | null;
  readonly object: Pick<Group, "matrixWorld">;
};

export type WorldBrushOutlineHandle = { readonly show: (hit: WorldPaintHit & { readonly geometry: BufferGeometry } | null) => void };

/** 🖌️ The outline, light on dark so that it reads on every texture; it follows `handle.show` without rendering React. */
export function WorldBrushOutline({ brush, handle }: { readonly brush: WorldPaintBrush; readonly handle: { current: WorldBrushOutlineHandle | null } }) {
  const invalidate = useThree((state) => state.invalidate);
  const groupRef = useRef<Group | null>(null);
  const hitRef = useRef<Parameters<WorldBrushOutlineHandle["show"]>[0]>(null);
  const geometry = useMemo(() => new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(BRUSH_OUTLINE_POINTS * 3), 3)), []);
  useEffect(() => () => geometry.dispose(), [geometry]);
  useEffect(() => {
    const show: WorldBrushOutlineHandle["show"] = (hit) => {
      hitRef.current = hit;
      const group = groupRef.current;
      if (!group) return;
      const position = hit?.geometry.getAttribute("position");
      const uv = hit?.geometry.getAttribute("uv");
      const face = hit?.face;
      let drawn = false;
      if (hit && face && position && uv) {
        const place = (vector: Vector3) => (group.parent ? group.parent.worldToLocal(vector) : vector).toArray() as [number, number, number];
        const corners = [face.a, face.b, face.c] as const;
        const points = corners.map((index) => place(new Vector3(position.getX(index), position.getY(index), position.getZ(index)).applyMatrix4(hit.object.matrixWorld)));
        const uvs = corners.map((index) => [uv.getX(index), uv.getY(index)] as [number, number]);
        const attribute = geometry.getAttribute("position") as BufferAttribute;
        drawn = writeBrushOutline(attribute.array as Float32Array, brush, place(hit.point.clone()), points as unknown as Parameters<typeof writeBrushOutline>[3], uvs as unknown as Parameters<typeof writeBrushOutline>[4]);
        attribute.needsUpdate = true;
      }
      group.visible = drawn;
      invalidate();
    };
    handle.current = { show };
    show(hitRef.current);
    return () => {
      handle.current = null;
    };
  }, [brush.radius, brush.square, geometry, handle, invalidate]);
  return (
    <group ref={groupRef} visible={false}>
      <lineLoop geometry={geometry} frustumCulled={false} renderOrder={998} raycast={() => null}>
        <lineBasicMaterial color="black" linewidth={3} depthTest={false} transparent opacity={0.6} />
      </lineLoop>
      <lineLoop geometry={geometry} frustumCulled={false} renderOrder={999} raycast={() => null}>
        <lineBasicMaterial color="white" depthTest={false} transparent />
      </lineLoop>
    </group>
  );
}
