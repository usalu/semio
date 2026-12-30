/** 🧮️ Counts submitted WebGPU work and texture creation without holding GPU objects. */
export function installRasterGpuTraceV1(): void {
  if (typeof GPUQueue === "undefined" || typeof GPUDevice === "undefined") return;
  const state = { submits: 0, textures: new Map<string, number>(), writes: new Map<string, number>() };
  const submit = GPUQueue.prototype.submit;
  const write = GPUQueue.prototype.writeTexture;
  const create = GPUDevice.prototype.createTexture;
  GPUQueue.prototype.submit = function (buffers) {
    state.submits++;
    return Reflect.apply(submit, this, [buffers]);
  };
  GPUQueue.prototype.writeTexture = function (destination, data, layout, extent) {
    const size = Array.isArray(extent) ? extent.join("×") : JSON.stringify(extent);
    const texture = destination.texture;
    const key = `${size} into ${texture.width}×${texture.height}`;
    state.writes.set(key, (state.writes.get(key) ?? 0) + 1);
    return Reflect.apply(write, this, [destination, data, layout, extent]);
  };
  GPUDevice.prototype.createTexture = function (description) {
    const size = Array.isArray(description.size) ? description.size.join("×") : JSON.stringify(description.size);
    const key = `${description.label ?? ""} ${description.format} ${size}`;
    state.textures.set(key, (state.textures.get(key) ?? 0) + 1);
    return Reflect.apply(create, this, [description]);
  };
  setInterval(() => {
    const textures = [...state.textures].sort((a, b) => b[1] - a[1]).slice(0, 12);
    const writes = [...state.writes].sort((a, b) => b[1] - a[1]).slice(0, 12);
    if (state.submits || textures.length || writes.length) console.info("[RASTER-GPU-TRACE]", JSON.stringify({ at: Date.now(), submits: state.submits, textures, writes }));
    state.submits = 0;
    state.textures.clear();
    state.writes.clear();
  }, 2000);
}
