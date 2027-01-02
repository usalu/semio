import { AlwaysStencilFunc, BackSide, CustomBlending, DecrementWrapStencilOp, FrontSide, Group, IncrementWrapStencilOp, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, NormalBlending, OneFactor, type Camera, type Plane, Vector3 } from "three";

/** 🎨 Blends the cap in the same render queue as its shared stencil passes. */
export function world3dSharedSectionCapBlend(opacity: number) {
  return { opacity, blending: opacity === 1 ? NormalBlending : CustomBlending, blendSrcAlpha: OneFactor, depthWrite: opacity === 1 } as const;
}

type Entry = { readonly source: Mesh; readonly opacity: number };
type Passes = { readonly back: Mesh; readonly front: Mesh; readonly cap: Mesh };
type SourcePasses = { readonly instances: Map<number, Passes>; readonly material: MeshBasicMaterial };

/** ✂️ Renders each translucent section with its own stencil mask and cap. */
export class World3dTranslucentSectionCaps {
  readonly group = new Group();
  private readonly back: MeshBasicMaterial;
  private readonly front: MeshBasicMaterial;
  private readonly inverse = new Matrix4();
  private readonly transform = new Matrix4();
  private readonly instance = new Matrix4();
  private readonly capTransform = new Matrix4();
  private readonly center = new Vector3();
  private readonly passes = new Map<Mesh, SourcePasses>();

  constructor(plane: Plane) {
    const stencil = (side: typeof BackSide | typeof FrontSide, operation: typeof IncrementWrapStencilOp | typeof DecrementWrapStencilOp) =>
      new MeshBasicMaterial({ side, transparent: true, forceSinglePass: true, clippingPlanes: [plane], colorWrite: false, depthWrite: false, depthTest: false, stencilWrite: true, stencilFunc: AlwaysStencilFunc, stencilFail: operation, stencilZFail: operation, stencilZPass: operation });
    this.back = stencil(BackSide, IncrementWrapStencilOp);
    this.front = stencil(FrontSide, DecrementWrapStencilOp);
    this.group.userData.world3dSectionExempt = true;
  }

  /** 🔄️ Updates geometry, appearance, layer masks, and group-relative world transforms. */
  sync(entries: readonly Entry[], prototype: Mesh, camera?: Camera): void {
    if (Array.isArray(prototype.material) || !(prototype.material as MeshBasicMaterial).isMeshBasicMaterial) throw new Error("section.cap-material");
    if (entries.some(({ opacity }) => !(opacity > 0 && opacity <= 1))) throw new Error("section.cap-opacity");
    const active = new Map(entries.map(({ source }) => [source, (source as InstancedMesh).isInstancedMesh ? (source as InstancedMesh).count : 1]));
    for (const [source, { instances, material }] of this.passes) {
      const count = active.get(source) ?? 0;
      for (const [index, passes] of instances) {
        if (index < count) continue;
        this.group.remove(passes.back, passes.front, passes.cap);
        instances.delete(index);
      }
      if (!instances.size) {
        material.dispose();
        this.passes.delete(source);
      }
    }
    this.group.updateWorldMatrix(true, false);
    this.inverse.copy(this.group.matrixWorld).invert();
    prototype.updateWorldMatrix(true, false);
    this.capTransform.multiplyMatrices(this.inverse, prototype.matrixWorld);
    const prototypeMaterial = prototype.material as MeshBasicMaterial;
    camera?.updateWorldMatrix(true, false);
    const ordered = entries.map((entry, index) => {
      entry.source.updateWorldMatrix(true, false);
      const sphere = entry.source.geometry.boundingSphere;
      const depth = camera ? (sphere ? this.center.copy(sphere.center) : this.center.set(0, 0, 0)).applyMatrix4(entry.source.matrixWorld).applyMatrix4(camera.matrixWorldInverse).z : 0;
      return { ...entry, index, depth };
    }).sort((left, right) => left.depth - right.depth || left.index - right.index);
    let order = 0;
    ordered.forEach(({ source, opacity }) => {
      const batch = (source as InstancedMesh).isInstancedMesh ? source as InstancedMesh : null;
      const count = batch ? batch.count : 1;
      if (!count) return;
      let sourcePasses = this.passes.get(source);
      if (!sourcePasses) {
        const material = prototypeMaterial.clone();
        material.transparent = true;
        material.blending = NormalBlending;
        material.forceSinglePass = true;
        material.depthTest = true;
        material.depthWrite = false;
        sourcePasses = { instances: new Map(), material };
        this.passes.set(source, sourcePasses);
      }
      const { instances, material } = sourcePasses;
      material.color.copy(prototypeMaterial.color);
      material.opacity = opacity * prototypeMaterial.opacity;
      for (let index = 0; index < count; index++) {
        let passes = instances.get(index);
        if (!passes) {
          const back = new Mesh(source.geometry, this.back);
          const front = new Mesh(source.geometry, this.front);
          back.onBeforeRender = (renderer) => renderer.clearStencil();
          const cap = new Mesh(prototype.geometry, material);
          cap.onAfterRender = (renderer) => renderer.clearStencil();
          for (const mesh of [back, front, cap]) {
            mesh.matrixAutoUpdate = false;
            mesh.frustumCulled = false;
            mesh.raycast = () => undefined;
            mesh.userData.world3dSectionExempt = true;
          }
          cap.userData.world3dSectionCap = true;
          this.group.add(back, front, cap);
          passes = { back, front, cap };
          instances.set(index, passes);
        }
        this.transform.copy(source.matrixWorld);
        if (batch) {
          batch.getMatrixAt(index, this.instance);
          this.transform.multiply(this.instance);
        }
        this.transform.premultiply(this.inverse);
        for (const [offset, mesh] of [passes.back, passes.front, passes.cap].entries()) {
          mesh.renderOrder = order * 3 + offset;
          mesh.layers.mask = source.layers.mask;
          mesh.matrix.copy(offset === 2 ? this.capTransform : this.transform);
          mesh.matrixWorldNeedsUpdate = true;
        }
        passes.back.geometry = source.geometry;
        passes.front.geometry = source.geometry;
        passes.cap.geometry = prototype.geometry;
        order++;
      }
    });
  }

  /** 🧹 Removes proxies while retaining reusable stencil materials. */
  clear(): void {
    this.group.clear();
    for (const { material } of this.passes.values()) material.dispose();
    this.passes.clear();
  }

  /** ♻️ Releases owned materials without disposing shared geometry. */
  dispose(): void {
    this.clear();
    this.back.dispose();
    this.front.dispose();
  }
}
