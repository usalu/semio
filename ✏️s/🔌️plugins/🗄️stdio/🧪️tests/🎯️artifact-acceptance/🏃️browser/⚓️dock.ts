/** ⚓️ Targets the actionable tab or Close button of one concrete Semiotic window. */
export function journeyDockControlV1(windowId:string,control:"activate"|"close"):string{
  const owner='[data-slot="mode-dock-tab"][data-window-id='+JSON.stringify(windowId)+']';
  return owner+(control==="activate"?' button[role="tab"]':' button[data-slot="mode-dock-tab-close"]');
}
