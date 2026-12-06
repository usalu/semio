# WebGPU Adapter in Headless Chromium on This Host (2026-12-05)

The Puzzle renderer requires WebGPU. Playwright Chromium 1248 (`~/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome`, not the headless shell) exposes an adapter with these flags. Probe page: `navigator.gpu.requestAdapter()`.

| Flags | Adapter |
| --- | --- |
| `--headless=new --enable-unsafe-webgpu --enable-features=Vulkan,WebGPUDeveloperFeatures --ignore-gpu-blocklist --use-angle=vulkan` | `amd / rdna-3` (real GPU via RADV) |
| `--headless=new --enable-unsafe-webgpu --use-webgpu-adapter=swiftshader --enable-features=Vulkan` | `google / swiftshader` (software, portable) |
| `--headless=new --enable-unsafe-webgpu --enable-features=Vulkan --use-vulkan=native --use-angle=vulkan` | none (promise pending) |

All runs used `--no-sandbox` and a fresh `--user-data-dir`. Without `--ignore-gpu-blocklist` (real GPU) or `--use-webgpu-adapter=swiftshader` (software), `requestAdapter()` returns null. That was the blocker reported in [claude-render-activation-dec05.md](claude-render-activation-dec05.md).
