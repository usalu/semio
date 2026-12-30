/** 📱️ Whether the phone's panel sheet is shown, and the way anything inside it closes it: without the second half the sheet cannot fold itself, on Escape or on its open tab. */
export function mobileSheetVisibilityV1(visible: boolean, dispatch: (action: { readonly type: "SET_MOBILE_PANEL_VISIBLE"; readonly value: boolean }) => void): Readonly<{ visible: boolean; onVisibleChange: (value: boolean) => void }> {
  return { visible, onVisibleChange: (value) => dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value }) };
}
