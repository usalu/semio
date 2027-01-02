declare module "@semio-tech/ui-react" {
  export * from "three";
  export { MeshBVH } from "three-mesh-bvh";
  export const sceneHostPort: { readonly three: typeof import("three") };
}

declare module "@semio-tech/ui/elements/Ports" {
  export const sceneHostPort: { readonly three: typeof import("three") };
}
