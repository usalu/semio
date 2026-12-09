/** 📷️ A measured, revision-addressed request to frame world-space canvas bounds. */
export interface Canvas2dFraming {
  readonly revision: number;
  readonly bounds: readonly [number,number,number,number];
  readonly padding: number;
}
export interface Canvas2dFrameCamera { readonly x: number; readonly y: number; readonly zoom: number }
/** 🛟️ CSS pixels at each viewport edge that window chrome (pill rows, docks) covers; the fit lands in the content rect left inside them. */
export interface Canvas2dFrameInsets { readonly top: number; readonly right: number; readonly bottom: number; readonly left: number }
export const NO_CANVAS_FRAME_INSETS: Canvas2dFrameInsets = Object.freeze({ top: 0,right: 0,bottom: 0,left: 0 });
/** 🖼️ Fits measured CSS dimensions inside `insets` plus the request padding, retaining finite cameras for points, lines and extreme zoom. Insets that are negative, non-finite or leave no content rect are ignored. */
export function fitCanvasFrame(request: Canvas2dFraming,width: number,height: number,insets: Canvas2dFrameInsets = NO_CANVAS_FRAME_INSETS): Canvas2dFrameCamera | null {
  const [x0,y0,x1,y1] = request.bounds;
  if (![x0,y0,x1,y1,width,height,request.padding].every(Number.isFinite) || width <= 0 || height <= 0 || request.padding < 0 || x1 < x0 || y1 < y0 || !Number.isInteger(request.revision) || request.revision < 0 || request.revision > 4294967295) return null;
  const dx = x1-x0, dy = y1-y0;
  if (!Number.isFinite(dx) || !Number.isFinite(dy)) return null;
  const usable = [insets.top,insets.right,insets.bottom,insets.left].every(inset => Number.isFinite(inset) && inset >= 0) && width-insets.left-insets.right > 0 && height-insets.top-insets.bottom > 0;
  const { top,right,bottom,left } = usable ? insets : NO_CANVAS_FRAME_INSETS;
  const zx = dx > 0 ? Math.max(1,width-left-right-2*request.padding)/dx : Infinity;
  const zy = dy > 0 ? Math.max(1,height-top-bottom-2*request.padding)/dy : Infinity;
  const zoom = dx === 0 && dy === 0 ? 1 : Math.max(.05,Math.min(32,zx,zy));
  return { x: x0*.5+x1*.5-(left-right)*.5/zoom,y: y0*.5+y1*.5-(top-bottom)*.5/zoom,zoom };
}
