import assert from "node:assert/strict";
export function mixedGridApp(input:string):string {
 for(const [before,after] of [
  [
    "    measureGrid:\"Choose",
    "    measureTarget:\"Measurement target\", measureSurface:\"Surface\", measureReferenceGrid:\"Reference grid\",\n    measureGrid:\"Choose"
  ],
  [
    "    measureGrid:\"Wählen",
    "    measureTarget:\"Messziel\", measureSurface:\"Oberfläche\", measureReferenceGrid:\"Referenzraster\",\n    measureGrid:\"Wählen"
  ],
  [
    "const measureCenter = element<HTMLButtonElement>(\"measure-center\");",
    "const measureCenter = element<HTMLButtonElement>(\"measure-center\");\nconst measureTarget = element<HTMLSelectElement>(\"measure-target\");\nconst measureTargetControl = element(\"measure-target-control\");"
  ],
  [
    "function gridMeasurementAvailable():boolean {\n return !!(model&&activeAxis(model)?.framing);\n}\n\nfunction measurementAvailable(): boolean {\n  if(gridMeasurementAvailable())return true;",
    "function gridMeasurementAvailable(): boolean {\n  const owner = model, axis = owner && activeAxis(owner);\n  if (!owner || !axis) return false;\n  for (const id of axis.gridBounds.keys()) {\n    if (owner.entities.has(id) && !owner.visibility?.hidden.has(id) && (!owner.isolation || owner.isolation.id === id)) return true;\n  }\n  return false;\n}\n\nfunction measurementAvailable(): boolean {\n  return surfaceMeasurementAvailable() || gridMeasurementAvailable();\n}\n\nfunction surfaceMeasurementAvailable(): boolean {"
  ],
  [
    "  const available = measurementAvailable();\n  measure.disabled",
    "  const surfaces = surfaceMeasurementAvailable(), grids = gridMeasurementAvailable();\n  const target = grids && (!surfaces || measureTarget.value === \"grid\") ? \"grid\" : \"surface\";\n  if (measureTarget.value !== target) {\n    measureTarget.value = target;\n    measured = [];\n    pickGeneration++;\n  }\n  measureTargetControl.hidden = !surfaces || !grids;\n  measureTarget.disabled = !measuring || !!operation || measureTargetControl.hidden;\n  const available = surfaces || grids;\n  measure.disabled"
  ],
  [
    "  const grid=gridMeasurementAvailable(),description=locale&&grid?labels[locale].measureGrid:notice;",
    "  const grid = target === \"grid\", description = locale && grid ? labels[locale].measureGrid : notice;"
  ],
  [
    "  if (close) measuring = false;",
    "  if (close) {\n    measuring = false;\n    measureTarget.value = \"surface\";\n  }"
  ],
  [
    "  measureCenter.textContent = text.measureCenter;",
    "  measureCenter.textContent = text.measureCenter;\n  element(\"measure-target-label\").textContent = text.measureTarget;\n  element(\"measure-target-surface\").textContent = text.measureSurface;\n  element(\"measure-target-grid\").textContent = text.measureReferenceGrid;"
  ],
  [
    "  if(isMeasure&&gridMeasurementAvailable()){",
    "  if(isMeasure&&measureTarget.value===\"grid\"){"
  ],
  [
    "measureClear.onclick = () => { resetMeasurement(); scheduleDraw(); };",
    "measureClear.onclick = () => { resetMeasurement(); scheduleDraw(); };\nmeasureTarget.onchange = () => { if (!measureTarget.disabled) { resetMeasurement(); scheduleDraw(); } };"
  ]
]){
  assert.equal(input.split(before!).length,2,before);
  input=input.replace(before!,()=>after!);
 }
 return input;
}
export function mixedGridHtml(input:string):string {
 const [before,after]=["                <button type=\"button\" id=\"measure-snap\"","                <label id=\"measure-target-control\" hidden><span id=\"measure-target-label\"></span> <select id=\"measure-target\"><option id=\"measure-target-surface\" value=\"surface\"></option><option id=\"measure-target-grid\" value=\"grid\"></option></select></label>\n                <button type=\"button\" id=\"measure-snap\""];
 assert.equal(input.split(before!).length,2,before);
 return input.replace(before!,()=>after!);
}
