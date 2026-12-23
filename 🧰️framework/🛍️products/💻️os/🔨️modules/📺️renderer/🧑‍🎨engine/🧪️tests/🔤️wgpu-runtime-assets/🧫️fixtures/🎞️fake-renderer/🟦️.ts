/** 🎞️ Stand-in for the wasm-bindgen renderer module the frame Worker imports: every door forwards to the doubles the running test put on the global scope. */
type FakeRenderer = { init(): { memory: WebAssembly.Memory }; install(): void; bootstrap(): never };

const fake = (): FakeRenderer => (globalThis as unknown as { semioFakeRenderer: FakeRenderer }).semioFakeRenderer;

export default async (): Promise<{ memory: WebAssembly.Memory }> => fake().init();
export const semioSetRuntimeAssets = (): void => fake().install();
export const semioWgpuWorkerBootstrap = (): never => fake().bootstrap();
