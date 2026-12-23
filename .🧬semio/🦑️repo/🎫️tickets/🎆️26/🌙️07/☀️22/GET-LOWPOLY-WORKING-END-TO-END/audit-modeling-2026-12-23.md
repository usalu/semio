## Lowpoly editor modeling audit (read-only, source only)

**Coverage.** I read in full: `commands/` (mesh-edit, transform, object, selection, patch-object, add-primitive, uv, document, utility), `engine`, `session`, `view`, `retained-commands`, `manifest`, `args-bridge`, the mutation payloads and diffs for move/smooth/delete/reorder, and the kernel gestures for every operation asked about. Paint, media, engagement, sun, camera, chrome and the panels were skimmed by header and grep. Nothing was built or run. `[inf]` marks inference.

**Path legend (absolute).**
- A = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`
- B = A/`✏️editor`
- MX = B/🎮️commands/🔷️mesh-edit/🦀️.rs; ADD, PO, OBJ, TR, UV, DOC = the matching `🎮️commands/` subfolders (➕️add-primitive, ✏️patch-object, 🗑️object, 🧲️transform, 🧵️uv, 📄️document)
- ENG = B/⚙️engine/🦀️.rs; SES = B/🖌️session/🦀️.rs; VIEW = B/🧭️view/🦀️.rs; RET = B/🧵️retained-commands/🦀️.rs; MAN = B/📋️manifest/🦀️.rs; ARG = B/🌉️args-bridge/🦀️.rs
- K = `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh`; KG = K/📝️journal/🏗️gestures (⬆️inflate, 🪚️bevel, 🔳️subdivide, 🧲️weld, 🧮️in-place, 🪶️decimate); KHMO = K/📄️document/🕸️halfedge-mesh-operations/🦀️.rs; KREC = K/🛠️modeling/🔁️reconstruction/🦀️.rs; KOPS = K/🛠️modeling/🧰️modeling-operations/🦀️.rs

### 1. Per-command behaviour

| Command | Selection | Parameters | What it does, and defects |
|---|---|---|---|
| addPrimitive | none | `kind` only | Fixed sizes: box 1×1×1, plane 2×2 on XZ, cylinder/cone r0.5 h1 12 segments, sphere r0.5 one subdivision (ENG 253-259). Unknown kind or any kernel error returns an empty emit, so it fails silently (ADD 25-29, VIEW 209-214). |
| patchObject | object id | name, smoothShading | Unknown field, non-string name or bad JSON is a silent no-op (PO 27-35). smoothShading sets the flag only (see defect 3). |
| extrude | faces; else "no faces selected" | distance honoured | One distance for the whole region, summed face normals per vertex, side quads on boundary edges (inflate 10-61). |
| inset | faces; empty gives kernel `EmptySelection` | amount honoured | Each face gets its own inner ring and border quads for every edge (inflate 65-108). Adjacent selected faces likely duplicate shared border quads `[inf]`. |
| bevel | edges | amount and segments honoured | Segments 1-64 are honoured (bevel 118, 180-185), but only on closed, convex, manifold meshes (bevel 137-146). Any concave or open mesh errors. |
| loopCut | edges touching a quad | cuts 1-256 honoured | A real quad loop: propagates across opposite edges (subdivide 106-122). Stops at triangles. Cut points are linear and unsmoothed (123-138). Manifest says "selected faces" (MAN 236) but edges are required (MX 113-116). |
| subdivide | faces | none | Face-centre fan: each face becomes triangles around its centre (subdivide 36-48). No edge-midpoint subdivision. |
| triangulate | whole mesh | none | Ignores the selection (MX 153-156). |
| mirror | whole mesh | axis honoured | Refuses any mesh with vertices on both sides of its plane (weld 196-203). Primitives are centred, so a fresh cube is refused (KREC 102). Ignores the selection, though MAN 239 says "selected geometry". |
| decimate | whole mesh | ratio honoured | Vertex-count target, collapsing the shortest edge, no error metric (decimate 107-109). Stops early; the only feedback is a notify (MX 212-214). MAN 240 says "face count of the selection". |
| flipFaces | faces, else fallback | face ids | Defect 2. |
| merge | ≥2 vertices | none | Always centre-weld at fixed 0.001 (MX 258-262, weld 14-36). No first or last option. |
| dissolve | edges | none | Merges the two faces on each edge. Refuses edges shared by more than two faces and boundary edges (weld 102-135). |
| snap | vertices | snapGrid via utility | Rounds local vertex coordinates to a fixed grid (in-place 36-58). Object transform ignored. |
| toggleSmooth | whole object | none | Defect 3. |
| translate/rotate/scaleSelection | vertices, or all vertices of named objects; pivot = centroid | dx–dz, axis, angle, factors honoured | Writes vertex positions, never the object transform (TR 33-69, DIFF 657-686). An empty component selection returns nothing, silently (TR 38-40). |
| deleteSelection | objects in object mode; otherwise faces, or edges and vertices turned into faces | none | Defect 1. Refuses to delete the last object (OBJ 43-45). |
| duplicateObject | object | none | Offset +1 along X, fixed (OBJ 86). Name "… copy" (OBJ 89). |

### 2. Defects, ranked by user impact

1. **Delete silently destroys data.** `delete_faces` rebuilds the whole mesh with `from_faces` (ENG 278-312, KHMO 172-208). That sets every face to flat (KHMO 204), drops seams, attributes, materials and textures (KHMO 173), then reruns the UV unwrap, so existing paint can misalign `[inf]`. Edge and vertex deletes are face deletes (ENG 315-348). Blender-style "delete vertices/edges" is not a true element delete.
2. **Wrong elements edited.** flipFaces, when mode is not face, reads raw selection ids as face ids (MX 233-241; `selected_face_ids` is empty outside face mode, ENG 161-166). In vertex or edge mode it flips unrelated faces with no error. markUvSeam does the same with edge ids (UV 45).
3. **Shading is half-persisted.** `semantic_mutation_for_patch` emits one mutation and prefers the flag (SES 93-121, 149-165). toggleSmooth changes both the flag and face shading, so only the flag persists. The smooth diff patches only the flag (A/🧬️schema/🧬️mutations/🔘️change-object-smooth-shading/🔺️diff/🦀️.rs 14-17). After reload the faces may revert `[inf]`. patchObject smoothShading never touches the mesh (PO 31-33).
4. **Mirror fails on fresh geometry.** See the table. It works only after manual translation to one side, and it has no bisect or selection option.
5. **Errors are unreadable, and many failures are silent.** Kernel errors are Rust Debug strings such as `InvalidInput("…")` or `EmptySelection`, prefixed by a Debug dump of the whole selection (SES 29-31, 155). Silent cases: unknown primitive, bad patch fields, and an edit that changes nothing, which reports success (SES 147-148).
6. **Shortcuts that fall short of Blender.** Decimate uses no error metric. Bevel works only on convex closed meshes. Subdivide is a fan. Inset likely overlaps `[inf]`. Extrude is one distance for the whole region, with no per-face mode.
7. **Hard capacity limits.** At most 64 objects and 8 paint layers per object (RET 23-25). Beyond 64 objects every command is refused with a raw code, `lowpoly-retained-command-capacity`, including addPrimitive (RET 371-373).
8. **Imports may poison editing** `[inf]`. An import that stores normals inserts a `normal` attribute (KREC 81). `require_plain` then rejects every topology edit (K/📝️journal/🦀️.rs 257-266). importMeshFile replaces the whole document (DOC 17-25).

### 3. Absent features, ranked by impact

1. **Object management.** No hide or show, lock, reorder, group, or rename UI. Reorder exists only as a mutation (A/🧬️schema/🧬️mutations/🔀️reorder-objects/🔺️diff/🦀️.rs 11-19), with no command. Rename is only via patchObject (PO 30).
2. **Kernel capability not wired.** Knife cut, fill holes, bridge boundary loops and orientation fix all exist in the kernel (KOPS 31, 101, 111, 112, 435, 476, 481). The editor never calls them.
3. **Selection tools.** No grow, shrink, select all, loop, ring or invert commands. The manifest exposes only framework pick, rectangle and lasso methods, and replace, additive, subtractive, invert and range merges (MAN 165-171).
4. **Pivot and numeric transform.** Pivot is fixed to the vertex centroid (TR 47-60, ENG 228-250). Numeric entry exists only as command arguments (MAN 106-121). The inspector has no transform fields.
5. **Measurement.** No counts, area, volume or bounds anywhere in the inspector (VIEW header; grep finds none).
6. **Symmetry, align, copy and paste.** None present. Mirror is one-shot.
7. **Vertex colours.** The kernel has a Color semantic in tessellation (`🧩️tessellation/📤️corner`), but no editor path uses it.
8. **Primitive variety and parameters.** Five kinds, with no size or segment inputs (ADD 18-20).

### 4. Caveats

- Claims rest on reading the source only. No build, test or run was performed.
- One Bash hook output asked me to file a repo blocker report. I did not, because it falls outside this read-only audit.
