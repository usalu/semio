/** 📐️ A bounded column for startup messages, progress and keyboard controls before the app mounts. */
const column = "position:fixed;display:flex;flex-direction:column;align-items:center;overflow:auto;overscroll-behavior:contain;box-sizing:border-box;overflow-wrap:anywhere;text-align:center;color-scheme:light dark;background:Canvas;color:CanvasText";
export const bootPanelStyle = column + ";inset:0;z-index:2147483647;justify-content:safe center;font:16px system-ui,sans-serif;background:light-dark(#f7f3e3,#001117);color:light-dark(#001117,#f7f3e3)";
export const bootNoticeStyle = column + ";inset-inline-end:0;inline-size:min(28rem,100%);max-block-size:50dvh;border:1px solid CanvasText;font:14px system-ui,sans-serif";
export const bootRowStyle = "box-sizing:border-box;flex:none;margin:0;inline-size:min(32rem,100%);padding:10px 12px;overflow-wrap:anywhere";
export const bootButtonStyle = bootRowStyle + ";font:inherit;min-block-size:44px;background:ButtonFace;color:ButtonText;border:0;border-block-start:1px solid CanvasText;border-radius:0;outline-offset:-3px;cursor:pointer";
