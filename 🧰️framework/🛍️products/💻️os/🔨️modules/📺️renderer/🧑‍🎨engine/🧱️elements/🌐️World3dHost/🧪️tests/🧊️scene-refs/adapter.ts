/** 🧊️ Adapts the Three ref-bearing JSX used by DOM-only World3d tests to real Three objects. */
import * as React from "react";
import { BufferGeometry, DirectionalLight, Group, LineSegments, Mesh, Points, type Object3D } from "three";

const Parent = React.createContext<Object3D | null>(null);
type Props = Record<string, any> & { sceneTag: string; children?: React.ReactNode; ref?: React.Ref<any> };
const setRef = (ref: React.Ref<any> | undefined, value: unknown) => { if (typeof ref === "function") ref(value); else if (ref && typeof ref === "object" && "current" in ref) (ref as React.MutableRefObject<unknown>).current = value; else if (ref != null) throw Error("scene-ref: unsupported ref"); };
function SceneRef(props: Props) {
  const parent = React.useContext(Parent), { sceneTag, children, ref } = props;
  const object = React.useMemo(() => {
    if (sceneTag === "primitive") { if (!props.object) throw Error("scene-ref: primitive requires an object"); return props.object; }
    if (sceneTag === "group") return new Group();
    if (sceneTag === "directionalLight") return new DirectionalLight();
    if (props.geometry !== undefined && !props.geometry?.isBufferGeometry) throw Error("scene-ref: unsupported geometry");
    const geometry = props.geometry ?? new BufferGeometry();
    if (sceneTag === "mesh") return new Mesh(geometry);
    if (sceneTag === "lineSegments") return new LineSegments(geometry);
    if (sceneTag === "points") return new Points(geometry);
    throw Error(`scene-ref: unsupported tag ${sceneTag}`);
  }, [sceneTag, props.object, props.geometry]);
  React.useLayoutEffect(() => {
    if (props.userData !== undefined) object.userData = props.userData;
    if (Array.isArray(props.position)) object.position?.fromArray(props.position);
    if (Array.isArray(props.scale)) object.scale?.fromArray(props.scale);
    if (Array.isArray(props.quaternion)) object.quaternion?.fromArray(props.quaternion);
    else if (props.quaternion?.isQuaternion) object.quaternion?.copy(props.quaternion);
    if (typeof props.visible === "boolean") object.visible = props.visible;
    if (props.name !== undefined) object.name = props.name;
    if (object.isObject3D && parent) parent.add(object);
    setRef(ref, object);
    return () => { setRef(ref, null); if (object.isObject3D && parent) parent.remove(object); };
  }, [object, parent, ref, props.userData, props.position, props.scale, props.quaternion, props.visible, props.name]);
  const attrs = Object.fromEntries(Object.entries(props).filter(([key]) => key !== "ref" && key !== "children" && key !== "sceneTag"));
  return React.createElement(Parent.Provider, { value: object.isObject3D ? object : parent }, React.createElement(sceneTag, attrs, children));
}
const tags = new Set(["group", "mesh", "lineSegments", "points", "primitive", "directionalLight"]);
export function sceneRuntimeV1<T extends Record<string, any>>(runtime: T): T {
  const wrap = (create: (...args: any[]) => any) => (type: unknown, props: Record<string, unknown>, ...rest: unknown[]) =>
    typeof type === "string" && tags.has(type) ? create(SceneRef, { ...props, sceneTag: type }, ...rest) : create(type, props, ...rest);
  return { ...runtime, ...(runtime.jsx ? { jsx: wrap(runtime.jsx) } : {}), ...(runtime.jsxs ? { jsxs: wrap(runtime.jsxs) } : {}), ...(runtime.jsxDEV ? { jsxDEV: wrap(runtime.jsxDEV) } : {}) };
}
