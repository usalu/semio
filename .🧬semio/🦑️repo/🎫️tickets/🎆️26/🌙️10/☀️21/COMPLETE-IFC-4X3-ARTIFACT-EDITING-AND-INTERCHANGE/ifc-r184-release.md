# Standalone IFC Pages R184

Staged and independently verified on December 29 at 13:58 UTC in the local Pages checkout. The build contains 8 static files and 6,470,467 bytes. Inventory SHA-256 `7dbc5624a1bf4ff2602940bd4ffea1f9e3c46b7e0e77a834a680c1f7b5b68276`. Commit and push remain with the user.

The editor shows changing operation stages immediately and updates repeated progress numbers at most once per 50 ms for the current stage. The existing cooperative IFC work, cancellation and terminal status still use their original operation controls.

- In a kernel probe of the 30,044-entity IFC benchmark, cold type extraction produced 576 triangles and delivered 1,412,193 progress callbacks at the browser's batch size of 1,024. The graph capture phases dominated. Receipts `20261229T135408877Z-6598-43ubtp` and `20261229T135432866Z-8318-0dftmu`.
- Three fresh-file cold previews in Chromium took 3502, 3559 and 3867 ms with R183 and 812, 702 and 709 ms with R184. These are click-to-visible-status wall times from the same machine and fixture. The median fell from 3559 to 709 ms. Export preserved all 1,145,465 source bytes, SHA-256 `b4e4956ebf3f092acd1cc0e2f95d37a98d77afdcc3ab00963cbd290d7987b601`, receipt `20261229T135806045Z-13799-052o6d`.
- Independent JSDOM clock and live-region checks verified repeated updates, distinct stages, cancellation and the final status. R183 had two expected failures in `20261229T135532808Z-9923-62quli`. The ordinary R184 three-file set passed 41 checks and 69 assertions in `20261229T135811846Z-13928-nrvn1a`. Strict TypeScript `20261229T135811846Z-13927-ckwz2h`.
- Two-build authentication `20261229T135655883Z-11938-ml4bpf`, guarded install `20261229T135806045Z-13798-heu2s7`, ordinary build `20261229T135811856Z-13929-i7symf`, ordinary byte comparison `20261229T135818488Z-14163-olo0wx`, stage `20261229T135818603Z-14172-at3ymx`, independent checkout `20261229T135829756Z-14484-j6o1jx`.
- The last full managed run was [R183](ifc-r183-release.md), 79 checks and 752 assertions. Native component-site acceptance and authoritative shared IFC editing remain open.
