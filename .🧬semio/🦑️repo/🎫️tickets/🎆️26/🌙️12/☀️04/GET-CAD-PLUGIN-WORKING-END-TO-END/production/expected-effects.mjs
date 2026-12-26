/** 🎯️ What each entry of the menus, the context menu and the Actions panel has to do, by its name; `n` is how many of the two drawn boxes are selected.
 * A check answers what is wrong, or null. "changes the page or says something" proves nothing: an entry can do either and still not act. */
const said = text => text.replace(/\d+ selected|Step: Ready|●Unsaved changes|Saving in this browser|[|\s]/g, "").length > 0;
const still = (b, a, words) => a.objects !== b.objects ? "the document changed" : said(words) ? null : "nothing happened and nothing was said";
const delta = (name, value) => (b, a, words, n) => n === 0 ? still(b, a, words) : a[name] === b[name] + value(n, b) ? null : `${name} ${b[name]} → ${a[name]} with ${n} selected`;
const tool = (b, a, words) => a.step !== "-" && a.step !== b.step ? null : said(words) ? null : "no tool step and nothing said";
const opens = (b, a, words) => a.dialogs > b.dialogs || a.fields !== b.fields || a.words !== b.words ? null : "nothing opened";
const changes = (name, what) => (b, a, words) => a[name] !== b[name] || said(words) ? null : `${what} stayed as it was and nothing was said`;

export const EXPECTED = [
  [/^Select All$/, "all objects selected", (b, a) => a.selected === a.count ? null : `${a.selected} of ${a.count} selected`],
  [/^Clear Selection$/, "nothing selected", (b, a) => a.selected === 0 ? null : `${a.selected} still selected`],
  [/^(Delete|Delete Object|Cut)$/, "the n selected objects go; with none, a notice", delta("count", n => -n)],
  [/^(Duplicate|Duplicate Object)$/, "n more objects; with none, a notice", delta("count", n => n)],
  [/^Copy$/, "document unchanged; with none selected, a notice", (b, a, words, n) => a.objects !== b.objects ? "the document changed" : n > 0 || said(words) ? null : "nothing was said"],
  [/^(Paste|Paste…)$/, "empty clipboard: a notice, document unchanged", still],
  [/^Hide Selected$/, "the n selected objects are not drawn; with none, a notice", delta("count", n => -n)],
  [/^(Hide Others|Isolate)$/, "only the n selected are drawn; with none, a notice", (b, a, words, n) => n === 0 ? still(b, a, words) : a.count === n ? null : `${a.count} objects drawn instead of ${n}`],
  [/^Lock Selected$/, "n more objects locked; with none, a notice", delta("locked", n => n)],
  [/^(Show All|Unlock Selected|Unlock All|End Isolation|Ungroup|Redo)$/, "nothing to do here: a notice, document unchanged", still],
  [/^Group$/, "two selected: grouped without a change of shape; fewer: a notice", (b, a, words, n) => n >= 2 ? (a.count === b.count ? null : "the object count changed") : still(b, a, words)],
  [/^Undo$/, "the last box goes", (b, a) => a.count === b.count - 1 ? null : `${b.count} → ${a.count} objects`],
  [/^Add Object$/, "one more object, or a notice", (b, a, words) => a.count === b.count + 1 || said(words) ? null : "no object and nothing said"],
  [/^(Translate|Rotate|Scale) Selection$|^(Move|Rotate|Mirror|Scale in 1D|Scale in 3D|Linear Array|Polar Array|Grid Array)$/, "a tool step, or a notice", tool],
  [/^(Arc|Circle|Construct Curve|Control Point Curve|Ellipse|Helix|Interpolated Curve|Line|Regular Polygon|Polyline|Rectangle( by 3 Points| from Centre)?|Slot|Construct Surface|Extrude Curve|Loft|Network Surface|Planar Surface|Plane|Sweep \([12] Rails?\)|Box|Cone|Cylinder|Pipe|Prism|Pyramid|Revolve|Sphere|Torus|Tube)$/, "that tool starts: a step, or a notice", tool],
  [/^(Offset Curve|Trim Surface|Boolean (Difference|Intersection|Union)|Draft|Offset Solid|Shell|Chamfer|Explode|Extrude Wire|Fillet|Join|Offset Surface|Split|Trim)$/, "that tool starts: a step, or a notice", tool],
  [/^(Aligned Dimension|Angle|Angle Dimension|Area|Distance|Linear Dimension|Note|Radius Dimension|Volume|Create Anchor|Plane from Face|Plane from Three Points|Start Tool…)$/, "a step, a result or a notice", tool],
  [/^Zoom to Selection$/, "the camera moves to the selection; with none, a notice", changes("camera", "the camera")],
  [/^(Zoom to All|(Top|Bottom|Front|Back|Left|Right|Isometric) [Vv]iew|Set Projection|Standard View…)$/, "the camera moves (or its choice opens)", (b, a, words) => a.camera !== b.camera || said(words) || a.fields !== b.fields ? null : "the camera stayed and nothing opened"],
  [/^(Wireframe|X-ray)$/, "the shading changes", changes("shading", "the shading")],
  [/^(Shaded|Shaded with [Ee]dges)$/, "shaded; already so, a notice", changes("shading", "the shading")],
  [/^(Sun|Toggle Sun)$/, "the sun is switched", changes("sun", "the sun")],
  [/^Set Sun (Azimuth|Elevation|Intensity)$/, "asks for the value", opens],
  [/^Export (?!Selected|Model…)/, "a file is downloaded", (b, a, words, n, seen) => seen.download ? null : "no download"],
  [/^Export Selected$/, "a download of the selection; with none, a notice", (b, a, words, n, seen) => n === 0 ? (said(words) && !seen.download ? null : "no notice") : seen.download ? null : "no download"],
  [/^(Export Model…|Export Document|Save In Play)$/, "a download or a choice of format", (b, a, words, n, seen) => seen.download || a.dialogs > b.dialogs || a.fields !== b.fields ? null : "no download and nothing opened"],
  [/^Import (CAD File|Document…)$/, "asks for a file", (b, a, words, n, seen) => seen.chooser ? null : "no file chooser"],
  [/^Add Layer$/, "a layer is added", changes("words", "the page")],
  [/^(Add Node|Rename Node|Drag Annotation|Edit Annotation|Delete Annotation|Rename Construction Plane|Delete Construction Plane|Rename Layer|Set Layer (Colour|Material|Hidden|Locked)|Move Layer|Delete Layer|Patch Object|Patch Selection)$/, "asks what is missing or says why not; no change by itself", (b, a, words) => said(words) || a.dialogs > b.dialogs || a.fields !== b.fields ? null : "nothing asked and nothing said"],
  [/^(Commit Checkpoint…|Create Alternative…|Switch Alternative…|Checkout Checkpoint…|Set Construction Plane…|Display Mode…|Pick Filter…|Object Snap…|Grid Step…|Section Plane…|Set (Layout|Driver|Appearance|Theme|Locale|Terminology|Selection Mode|Granularity|Active Example)…|Keyboard Shortcuts|Open Tasks|Open Hub and Spaces)$/, "its form or panel opens", opens],
  [/^(Pick (everything|objects only|faces only|edges only|vertices only)|Next pick filter|No section|Section along [XYZ]|Section on or off|Flip section side|Move section (forward|back))$/, "the view setting changes, or a notice", changes("view", "the view setting")],
  [/^(Shape|Building|Energy|Structure Classic)$/, "that window is focused", changes("words", "the page")],
  [/^(Artifact|Catalogue|Inspection|History)$/, "that panel opens", changes("words", "the page")],
  [/^(Show or Hide the Menu Bar|Reset panels|Fullscreen|View with…|Edit with…)$/, "the screen changes", changes("words", "the page")],
];
export const expectedOf = name => EXPECTED.find(([pattern]) => pattern.test(name));
