import { mock } from "bun:test";
import * as three from "three";
import { MeshBVH } from "three-mesh-bvh";
mock.module("@semio-tech/ui-react", () => ({ ...three, MeshBVH, sceneHostPort: {three} }));
