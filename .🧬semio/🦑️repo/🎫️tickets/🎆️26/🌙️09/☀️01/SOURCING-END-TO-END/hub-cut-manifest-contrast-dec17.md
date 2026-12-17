# Hub Cut Manifest Contrast

Read-only inspection compared held cuts `c12174b71443` and `ddb5623e9f50` with live source. Neither cut contains the newly missing retirement package, but neither cut's IO control or JSON companion manifest references it. Live references the missing package in both. All 23 existing decode manifests in each view have their direct regular, dev and build path dependencies present.

A separate static traversal from the Hub Cargo manifest followed direct path dependencies, including target-specific sections, and visited 600 manifests per view. It found zero missing direct path manifests in either cut and three in live: decode retirement referenced by OS store/read and IO control, and `semio-plugin-decl-projection` referenced by OS plugin declaration/app. The traversal left 1,328 workspace dependency edges unresolved per view; it is not a full Cargo graph, feature, lock, source, compile or runtime proof.

The newer ddb cut is promising with respect to the exact retirement manifest regression, but has the independently recorded missing `first-asks` TypeScript import. An explicit cut route must address that startup dependency and its own ordinary acceptance requirements. No build, source mutation, or snapshot promotion was performed.
