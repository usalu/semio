/** 🌅️ The id of the static first view a release document may carry beside `#root`: the welcome the browser paints before the client has loaded. */
export const FIRST_VIEW_ELEMENT_ID = "semio-first-view";

/** 🌅️ Takes the static first view off the document once the client shows the screen it stood in for: in the frame after the commit that shows it, so no frame is without a welcome. The view is out of the flow (fixed, inert), so taking it off moves nothing. Returns whether there was one. */
export function releaseFirstView(document: Pick<Document, "getElementById">): boolean {
  const view = document.getElementById(FIRST_VIEW_ELEMENT_ID);
  view?.remove();
  return view !== null;
}
