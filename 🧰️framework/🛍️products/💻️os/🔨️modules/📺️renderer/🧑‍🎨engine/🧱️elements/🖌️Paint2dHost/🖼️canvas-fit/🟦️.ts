/** 🖼️ When a surface frames its whole canvas by itself: a document without layers got its first one on another canvas, as an import does. */
export interface Paint2dFrameV1 { readonly canvas: string; readonly layers: number }

/** 📐️ The canvas and layer count of one document payload; `null` while there is none. */
export function paint2dFrameV1(documentSyncJson: string | undefined): Paint2dFrameV1 | null {
  try {
    const parsed = JSON.parse(documentSyncJson || "null") as { readonly canvas?: unknown; readonly layers?: unknown } | null;
    return parsed?.canvas && Array.isArray(parsed.layers) ? { canvas: JSON.stringify(parsed.canvas), layers: parsed.layers.length } : null;
  } catch {
    return null;
  }
}

/** 🗃️ Projects the current document once per surface and reuses it until its source changes. */
export function createPaint2dFrameReaderV1(parse:typeof paint2dFrameV1=paint2dFrameV1):(json:string|undefined)=>Paint2dFrameV1|null {
  let has=false,source:string|undefined,frame:Paint2dFrameV1|null=null;
  return json=>{if(!has||source!==json){has=true;source=json;frame=parse(json);}return frame;};
}

/** 🚦️ True once, on the payload that brings the first layer together with the new canvas. */
export function paint2dNeedsFitV1(previous: Paint2dFrameV1 | null, next: Paint2dFrameV1 | null): boolean {
  return previous !== null && next !== null && previous.layers === 0 && next.layers > 0 && previous.canvas !== next.canvas;
}
