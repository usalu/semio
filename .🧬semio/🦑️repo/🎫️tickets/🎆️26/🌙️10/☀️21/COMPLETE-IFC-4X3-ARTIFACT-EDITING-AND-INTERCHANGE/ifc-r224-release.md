# IFC editor R224 release evidence

R224 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,535,890 bytes. Inventory SHA-256 is `f5b95de0db611a67a47c266b5d639a6de7e8d4e839a1fb8883c6ae150234b6fe`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 opening refinement now refreshes the selected isolated geometry without closing the isolation. The shared derived-view helper uses the latest accepted products and textures and retains the current camera, center and radius. Closing isolation restores the previous unrestricted camera and shows the latest refined full model. Source and selection changes are fenced, and cancellation preserves the previous isolated canvas and bytes. A separate instrumented browser candidate verified exact camera and framing continuity, new mesh identity, and preservation of the saved unrestricted camera. [Isolation verification](ifc-refine-isolation-plan.md)

At 390 px, pressing Enter on Refine formerly lost focus when the first admission left work remaining. The corrected build returns keyboard focus to the available control so another Enter can retry. On completion the viewport is the next focus target. If the user moved focus during refinement, the editor preserves that choice. Exact Chromium validated both paths, the isolated slab, and the existing unrestricted and storey isolation workflows.

| Verification | Run |
| --- | --- |
| R223 keyboard focus regression | `20261229T181614771Z-61527-zuw8ib` |
| Composed strict TypeScript and two-build authentication | `20261229T181826977Z-97765-nsc3km`, `20261229T181840682Z-1886-cp448w` |
| Exact Chromium, six tests and 43 assertions | `20261229T181849724Z-4491-tuq5k1` |
| Independent instrumented isolation browser | `20261229T181752054Z-88241-2aj5dd` |
| Guarded install, ordinary build and ordinary TypeScript | `20261229T181924161Z-14443-94kvo0`, `20261229T181939200Z-18401-p5qlr6`, `20261229T181939201Z-18402-nhmv9v` |
| Ordinary build byte match | `20261229T181945606Z-20143-2h3g6y` |
| Stage and independent installed byte comparison | `20261229T181953056Z-22223-c6jvmb`, `20261229T181957128Z-23523-gmccxt` |

Exact R224 passed 133 Chromium tests and 1,300 assertions across 107 files in eight sequential slices (`20261229T181939200Z-18403-xkcnuq`). Independent receipt verification matched the case code SHA `b5587b37b9c2f5c62d75ead08c9546b2140a215399294fb68469843a16638642` (`20261229T182253985Z-73126-4q5zkt`). Managed native compilation and authenticated shared editing are open. [R223 browser evidence](ifc-r223-release.md) · [Production gates](ifc-production-gates.md)

Stock Firefox 162.0.1 in an isolated profile retained Refine focus after the partial result, focused the viewport after completion and downloaded the original two-slab source byte for byte (`20261229T182521710Z-13404-fw9yay`). The headless BiDi input harness delivered Enter/Space key events but did not activate an unmodified native control, so this Firefox case verified focus after programmatic button activation. Actual keyboard activation remains covered by exact Chromium.
