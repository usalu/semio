/** 🔶️ WebGL2 {@link RenderBackend}: one interleaved vertex buffer, one skin buffer, one global index buffer and one VAO for the whole scene; per draw only uniforms and `drawElements`.
 *
 * Draw order and state come from the frame: opaque triangles (depth write, back-face culling unless double-sided, polygon offset so lines stay visible), blended triangles (premultiplied alpha, no depth write), lines (depth `LEQUAL`, unlit, 1 device pixel wide — WebGL guarantees no wider lines).
 * Skinning reads a float palette texture. The canvas backing store follows `cssSize * pixelRatio`. Context loss is handled: `webglcontextlost` is cancelled, resources are rebuilt from the retained scene on `webglcontextrestored`, and `onStatus` tells the owner.
 * Where a frame has lines, unlit opaque surfaces show the contour of their round parts in the colour of the first line, so a tube without sharp edges is a drawing too; the software backend shades flat faces and has no contour.
 * The draw loop allocates nothing: uniforms are set from the frame arrays by offset, state changes are tracked.
 * @see ../🧬️contract/🟦️.ts */
import type { Operation } from "../../🧬️schema/🟦️.ts";
import { Pace, silentOperation } from "../../⏱️operation/🟦️.ts";
import { MATERIAL_STRIDE, SKIN_STRIDE, VERTEX_STRIDE, type BackendStatus, type Frame, type RenderBackend, type RenderStyle, type Scene } from "../🧬️contract/🟦️.ts";
import { DEPTH_SOURCE, FRAGMENT_SOURCE, VERTEX_SOURCE } from "./🎨️shaders/🟦️.ts";

type Uniforms = Record<"viewProjection" | "model" | "palette" | "paletteOffset" | "base" | "emissiveUnlit" | "surface" | "contour" | "eye" | "lightDirection" | "lightColor" | "sky" | "ground" | "shadows" | "sun" | "overhead" | "sunMap" | "skyMap", WebGLUniformLocation | null>;

type ShadowPass = { program: WebGLProgram; viewProjection: WebGLUniformLocation | null; model: WebGLUniformLocation | null; palette: WebGLUniformLocation | null; paletteOffset: WebGLUniformLocation | null; size: number; textures: WebGLTexture[]; targets: WebGLFramebuffer[] };

/** 📏️ Side of a shadow map in texels: fine enough that a 30 m site keeps edges below 1 cm; smaller on small canvases. */
const shadowSizeOf = (canvasPixels: number, limit: number): number => Math.min(limit, canvasPixels < 400_000 ? 2048 : 4096);

/** 🎮️ The WebGL2 backend. Create it with {@link createWebGl2Backend}. */
export class WebGl2Backend implements RenderBackend {
  readonly kind = "webgl2";
  private gl: WebGL2RenderingContext;
  private program: WebGLProgram | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private buffers: WebGLBuffer[] = [];
  private palette: WebGLTexture | null = null;
  private paletteRows = 0;
  private uniforms!: Uniforms;
  private scene: Scene | null = null;
  private lost = false;
  private pixels = new Uint8Array(0);
  private shadow: ShadowPass | null = null;
  private cast = new Float32Array(0);
  private next = new Float32Array(0);
  private unshadowed: WebGLTexture | null = null;
  private readonly onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    this.onStatus?.("lost");
  };
  private readonly onRestored = () => {
    this.lost = false;
    this.initialise();
    if (this.scene) this.upload(this.scene);
    this.onStatus?.("restored");
  };

  readonly canvas: HTMLCanvasElement;private readonly onStatus?: (status: BackendStatus) => void;
  constructor(canvas: HTMLCanvasElement, onStatus?: (status: BackendStatus) => void) {
    this.canvas = canvas;
    this.onStatus = onStatus;
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: true, powerPreference: "high-performance" });
    if (!gl) throw new Error("webgl2 unavailable");
    this.gl = gl;
    canvas.addEventListener("webglcontextlost", this.onLost);
    canvas.addEventListener("webglcontextrestored", this.onRestored);
    this.initialise();
    this.onStatus?.("ready");
  }

  private compile(type: number, source: string): WebGLShader {
    const gl = this.gl;
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(`shader: ${gl.getShaderInfoLog(shader)}`);
    return shader;
  }

  private initialise(): void {
    const gl = this.gl;
    const program = gl.createProgram()!;
    gl.attachShader(program, this.compile(gl.VERTEX_SHADER, VERTEX_SOURCE));
    gl.attachShader(program, this.compile(gl.FRAGMENT_SHADER, FRAGMENT_SOURCE));
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(`program: ${gl.getProgramInfoLog(program)}`);
    this.program = program;
    const u = (name: string) => gl.getUniformLocation(program, name);
    this.uniforms = {
      viewProjection: u("uViewProjection"), model: u("uModel"), palette: u("uPalette"), paletteOffset: u("uPaletteOffset"), base: u("uBase"), emissiveUnlit: u("uEmissiveUnlit"), surface: u("uSurface"), contour: u("uContour"),
      eye: u("uEye"), lightDirection: u("uLightDirection"), lightColor: u("uLightColor"), sky: u("uSky"), ground: u("uGround"),
      shadows: u("uShadows"), sun: u("uSun"), overhead: u("uOverhead"), sunMap: u("uSunMap"), skyMap: u("uSkyMap"),
    };
    this.shadow = null;
    this.cast = new Float32Array(0);
    this.unshadowed = gl.createTexture();
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.unshadowed);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, 1, 1);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    gl.activeTexture(gl.TEXTURE0);
    this.vao = null;
    this.buffers = [];
    this.palette = null;
  }

  private vertexBuffer: WebGLBuffer | null = null;

  private shadowPass(size: number): ShadowPass {
    const gl = this.gl;
    if (this.shadow?.size === size) return this.shadow;
    const program = this.shadow?.program ?? gl.createProgram()!;
    if (!this.shadow) {
      gl.attachShader(program, this.compile(gl.VERTEX_SHADER, VERTEX_SOURCE));
      gl.attachShader(program, this.compile(gl.FRAGMENT_SHADER, DEPTH_SOURCE));
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(`shadow program: ${gl.getProgramInfoLog(program)}`);
    } else this.releaseMaps(this.shadow);
    const textures: WebGLTexture[] = [], targets: WebGLFramebuffer[] = [];
    for (let i = 0; i < 2; i++) {
      const texture = gl.createTexture()!, target = gl.createFramebuffer()!;
      gl.activeTexture(gl.TEXTURE1 + i);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, size, size);
      for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL]] as const) gl.texParameteri(gl.TEXTURE_2D, name, value);
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, texture, 0);
      textures.push(texture);
      targets.push(target);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.activeTexture(gl.TEXTURE0);
    const u = (name: string) => gl.getUniformLocation(program, name);
    this.cast = new Float32Array(0);
    return (this.shadow = { program, viewProjection: u("uViewProjection"), model: u("uModel"), palette: u("uPalette"), paletteOffset: u("uPaletteOffset"), size, textures, targets });
  }

  private releaseMaps(pass: ShadowPass): void {
    for (const t of pass.textures) this.gl.deleteTexture(t);
    for (const t of pass.targets) this.gl.deleteFramebuffer(t);
  }

  /** 🌒️ Draws the two depth maps, only when the light, the pose or the opaque draws changed: orbiting reuses them, so shadows cost a lookup and never flicker. */
  private renderShadows(frame: Frame): ShadowPass {
    const gl = this.gl, scene = this.scene!, light = frame.light;
    const pass = this.shadowPass(shadowSizeOf(this.canvas.width * this.canvas.height, gl.getParameter(gl.MAX_TEXTURE_SIZE) as number));
    let opaque = 0;
    while (opaque < frame.drawCount && frame.draws[opaque]!.pass === 0) opaque++;
    const length = 32 + opaque + frame.matrices.length + frame.palette.length;
    if (this.next.length !== length) this.next = new Float32Array(length);
    const state = this.next;
    state.set(light.sun, 0);
    state.set(light.overhead, 16);
    for (let i = 0; i < opaque; i++) state[32 + i] = frame.draws[i]!.primitive;
    state.set(frame.matrices, 32 + opaque);
    state.set(frame.palette, 32 + opaque + frame.matrices.length);
    let same = this.cast.length === length;
    for (let i = 0; same && i < length; i++) same = this.cast[i] === state[i];
    if (same) return pass;
    this.next = this.cast;
    this.cast = state;
    gl.useProgram(pass.program);
    gl.uniform1i(pass.palette, 0);
    gl.viewport(0, 0, pass.size, pass.size);
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1.5, 2);
    for (const [map, matrix] of [light.sun, light.overhead].entries()) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, pass.targets[map]!);
      gl.clearDepth(1);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.uniformMatrix4fv(pass.viewProjection, false, matrix);
      for (let i = 0; i < opaque; i++) {
        const d = frame.draws[i]!, p = scene.primitives[d.primitive]!;
        gl.uniformMatrix4fv(pass.model, false, frame.matrices, d.matrixOffset, 16);
        gl.uniform1i(pass.paletteOffset, d.paletteOffset);
        gl.drawElements(gl.TRIANGLES, d.indexCount ?? p.indexCount, gl.UNSIGNED_INT, p.indexStart * 4);
      }
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return pass;
  }

  updateVertices(vertexStart: number, vertexCount: number): void {
    const gl = this.gl, scene = this.scene;
    if (this.lost || !scene || !this.vertexBuffer || vertexCount <= 0) return;
    this.cast = new Float32Array(0);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vertexBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, vertexStart * VERTEX_STRIDE * 4, scene.vertices, vertexStart * VERTEX_STRIDE, vertexCount * VERTEX_STRIDE);
  }

  private upload(scene: Scene): void {
    const gl = this.gl;
    for (const b of this.buffers) gl.deleteBuffer(b);
    this.buffers = [];
    this.vertexBuffer = null;
    if (this.vao) gl.deleteVertexArray(this.vao);
    if (this.palette) gl.deleteTexture(this.palette);
    this.cast = new Float32Array(0);
    this.vao = gl.createVertexArray();
    gl.bindVertexArray(this.vao);
    const make = (target: number, data: ArrayBufferView): WebGLBuffer => {
      const b = gl.createBuffer()!;
      gl.bindBuffer(target, b);
      gl.bufferData(target, data, gl.STATIC_DRAW);
      this.buffers.push(b);
      return b;
    };
    this.vertexBuffer = make(gl.ARRAY_BUFFER, scene.vertices);
    const bytes = VERTEX_STRIDE * 4;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, bytes, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, bytes, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, bytes, 24);
    if (scene.skinning) {
      make(gl.ARRAY_BUFFER, scene.skinning);
      const sb = SKIN_STRIDE * 4;
      gl.enableVertexAttribArray(3);
      gl.vertexAttribPointer(3, 4, gl.FLOAT, false, sb, 0);
      gl.enableVertexAttribArray(4);
      gl.vertexAttribPointer(4, 4, gl.FLOAT, false, sb, 16);
    } else {
      gl.disableVertexAttribArray(3);
      gl.vertexAttrib4f(3, 0, 0, 0, 0);
      gl.disableVertexAttribArray(4);
      gl.vertexAttrib4f(4, 0, 0, 0, 0);
    }
    make(gl.ELEMENT_ARRAY_BUFFER, scene.indices);
    gl.bindVertexArray(null);
    this.paletteRows = Math.max(scene.jointCount, 1);
    this.palette = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.palette);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 4, this.paletteRows, 0, gl.RGBA, gl.FLOAT, new Float32Array(this.paletteRows * 16));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  }

  load(scene: Scene): void {
    this.scene = scene;
    if (!this.lost) this.upload(scene);
  }

  resize(cssWidth: number, cssHeight: number, pixelRatio: number): void {
    const w = Math.max(1, Math.round(cssWidth * pixelRatio)), h = Math.max(1, Math.round(cssHeight * pixelRatio));
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
  }

  render(frame: Frame, style: RenderStyle, operation: Operation = silentOperation): void {
    const gl = this.gl;
    if (this.lost || gl.isContextLost() || !this.scene || !this.vao) return;
    const pace = new Pace(operation, 256);
    pace.check();
    const scene = this.scene, u = this.uniforms, bg = style.background, m = frame.materials, light = frame.light;
    gl.bindVertexArray(this.vao);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.palette);
    if (scene.jointCount > 0) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 4, scene.jointCount, gl.RGBA, gl.FLOAT, frame.palette);
    const shadow = light.shadows ? this.renderShadows(frame) : null;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(bg[0] * bg[3], bg[1] * bg[3], bg[2] * bg[3], bg[3]);
    gl.clearDepth(1);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniform1i(u.palette, 0);
    gl.uniform1i(u.shadows, shadow ? 1 : 0);
    gl.uniform1i(u.sunMap, 1);
    gl.uniform1i(u.skyMap, 2);
    if (shadow) {
      gl.uniformMatrix4fv(u.sun, false, light.sun);
      gl.uniformMatrix4fv(u.overhead, false, light.overhead);
    }
    for (let i = 0; i < 2; i++) {
      gl.activeTexture(gl.TEXTURE1 + i);
      gl.bindTexture(gl.TEXTURE_2D, shadow ? shadow.textures[i]! : this.unshadowed);
    }
    gl.activeTexture(gl.TEXTURE0);
    gl.uniformMatrix4fv(u.viewProjection, false, frame.viewProjection);
    gl.uniform3f(u.eye, frame.eye[0]!, frame.eye[1]!, frame.eye[2]!);
    gl.uniform3f(u.lightDirection, light.direction[0]!, light.direction[1]!, light.direction[2]!);
    gl.uniform3f(u.lightColor, light.color[0]!, light.color[1]!, light.color[2]!);
    gl.uniform3f(u.sky, light.sky[0]!, light.sky[1]!, light.sky[2]!);
    gl.uniform3f(u.ground, light.ground[0]!, light.ground[1]!, light.ground[2]!);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.frontFace(gl.CCW);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1, 1);
    let edge = -1;
    for (let i = 0; i < frame.drawCount && edge < 0; i++) if (frame.draws[i]!.pass === 2) edge = frame.draws[i]!.material * MATERIAL_STRIDE;
    let pass = -1, culling = true;
    for (let i = 0; i < frame.drawCount; i++) {
      try {
        pace.tick(1, i / frame.drawCount);
      } catch (error) {
        gl.bindVertexArray(null);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
        throw error;
      }
      const d = frame.draws[i]!, p = scene.primitives[d.primitive]!, o = d.material * MATERIAL_STRIDE;
      if (d.pass !== pass) {
        pass = d.pass;
        if (pass === 1) {
          gl.enable(gl.BLEND);
          gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
          gl.depthMask(false);
        } else if (pass === 2) {
          gl.disable(gl.BLEND);
          gl.depthMask(true);
          gl.disable(gl.POLYGON_OFFSET_FILL);
        }
      }
      const doubleSided = m[o + 10] === 1;
      if (pass !== 2 && culling === doubleSided) {
        if (doubleSided) gl.disable(gl.CULL_FACE);
        else gl.enable(gl.CULL_FACE);
        culling = !doubleSided;
      }
      gl.uniformMatrix4fv(u.model, false, frame.matrices, d.matrixOffset, 16);
      gl.uniform1i(u.paletteOffset, d.paletteOffset);
      gl.uniform4f(u.base, m[o]!, m[o + 1]!, m[o + 2]!, m[o + 3]!);
      gl.uniform4f(u.emissiveUnlit, m[o + 4]!, m[o + 5]!, m[o + 6]!, pass === 2 ? 1 : m[o + 7]!);
      gl.uniform4f(u.surface, m[o + 8]!, m[o + 9]!, m[o + 10]!, m[o + 11]!);
      if (edge >= 0) gl.uniform4f(u.contour, m[edge]! + m[edge + 4]!, m[edge + 1]! + m[edge + 5]!, m[edge + 2]! + m[edge + 6]!, pass === 0 ? 1 : 0);
      else gl.uniform4f(u.contour, 0, 0, 0, 0);
      gl.drawElements(pass === 2 ? gl.LINES : gl.TRIANGLES, d.indexCount ?? p.indexCount, gl.UNSIGNED_INT, p.indexStart * 4);
    }
    gl.bindVertexArray(null);
  }

  readPixels(): Uint8ClampedArray {
    const gl = this.gl, w = this.canvas.width, h = this.canvas.height;
    if (this.pixels.length !== w * h * 4) this.pixels = new Uint8Array(w * h * 4);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, this.pixels);
    const out = new Uint8ClampedArray(w * h * 4);
    for (let y = 0; y < h; y++) {
      const s = (h - 1 - y) * w * 4;
      for (let x = 0; x < w * 4; x += 4) {
        const a = this.pixels[s + x + 3]!;
        const k = a > 0 ? 255 / a : 0;
        out[y * w * 4 + x] = this.pixels[s + x]! * k;
        out[y * w * 4 + x + 1] = this.pixels[s + x + 1]! * k;
        out[y * w * 4 + x + 2] = this.pixels[s + x + 2]! * k;
        out[y * w * 4 + x + 3] = a;
      }
    }
    return out;
  }

  dispose(): void {
    this.canvas.removeEventListener("webglcontextlost", this.onLost);
    this.canvas.removeEventListener("webglcontextrestored", this.onRestored);
    const gl = this.gl;
    for (const b of this.buffers) gl.deleteBuffer(b);
    if (this.vao) gl.deleteVertexArray(this.vao);
    if (this.palette) gl.deleteTexture(this.palette);
    if (this.program) gl.deleteProgram(this.program);
    if (this.unshadowed) gl.deleteTexture(this.unshadowed);
    if (this.shadow) {
      this.releaseMaps(this.shadow);
      gl.deleteProgram(this.shadow.program);
      this.shadow = null;
    }
    this.buffers = [];
    this.scene = null;
  }
}

/** 🏭️ Creates the WebGL2 backend on `canvas`; throws when WebGL2 is unavailable. `onStatus` reports ready, lost and restored. */
export const createWebGl2Backend = (canvas: HTMLCanvasElement, onStatus?: (status: BackendStatus) => void): RenderBackend => new WebGl2Backend(canvas, onStatus);
