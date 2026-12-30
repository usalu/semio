# Staffage production release

The playground supports per-figure movement paths. Artists can adjust coordinates, drag or move waypoints by keyboard, reorder them and preview travel against the timeline. Position and route-facing feed the planar and 3D views. Plan SVG exports include pose, position and rotation at the playhead. Scene links and local saves include the path.

The export fixes keep nested SVG namespaces and pattern references intact. The browser recorder checks canvas streaming support, uses automatic frame capture when needed and releases streaming resources on completion. The local archive refreshes from storage before an edit and preserves unsaved events through incoming storage notifications, including when a quota prevents writes.

Preview loading and errors remain exposed to assistive technology while the drawings stay decorative. Mobile inputs and their checkbox labels have larger touch targets. The separate audit records interaction and layout probes.

The alternate catalog style index loads when a view requests a rendition or the complete catalog is checked. On the same catalog inputs, the entry shrank from 2,852,877 to 2,411,988 bytes, or 15.5%. Its local gzip size fell from 744,946 to 715,215 bytes.

## Verification

- The React suites cover path sampling against Three.js, playable tracks, drag and keyboard navigation, scene routing, persistence, SVG output and export capability handling.
- The native React run passed 541 tests and skipped one across 56 files. The focused route run also checked the stored and shared representations against the route schema using Ajv. The site suite passed 11 tests. The site TypeScript check passed.
- After splitting the alternate styles index, five focused React suites passed 77 tests with one long-level test skipped. The final site TypeScript check passed.
- The source candidate opened the playground and exercised basic waypoint creation, plan navigation and SVG download in Chromium and WebKit at mobile viewport sizes.
- The final static build passed walking and cycling waypoint editing, reload persistence, link restoration and plan SVG geometry checks in Chromium and WebKit. Chromium also loaded and selected an alternate style. Chromium showed no document overflow at desktop, tablet, phone portrait or phone landscape sizes. The local DOMContentLoaded samples were 80–98 ms.
- Both browsers decoded changing frames in MP4 and WebM exports from the static candidate. The final WebKit build wrote an AC1024 DWG after a reload. An earlier scripted WebKit reload produced a transient fetch error whose cause was not isolated. The Firefox runner could not initialize its temporary profile on this host.
- The release target timed out while resolving through the fleet. Native Vite runs the authored release configuration and still checks the catalog. See repo blocker `g1-m03-413`.
- A native release ran the full catalog gate before the process was terminated during chunk rendering. The recovery configuration uses the gate's successful results only for an exact authored file revision. Newly changed content runs the same native validator. The recovery build uses the authored release plugins with one code-minification pass.

## Pages handoff

The deploy checkout is `/Users/ueli/Documents/staffage.semio-tech.com`. The 2,902-file release was copied there and verified byte for byte. The check covered the referenced document assets, host name and absence of unresolved catalog markers. The copied build is ready for its owner to commit and push.
