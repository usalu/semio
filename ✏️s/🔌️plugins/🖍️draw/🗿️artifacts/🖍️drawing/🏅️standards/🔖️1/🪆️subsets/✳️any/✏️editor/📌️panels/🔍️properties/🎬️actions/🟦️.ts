/** 🎛️ Cheap selection eligibility for existing semantic inspector commands. */
export interface DrawingSelectionActionEligibility {
 count:number;
 complete:boolean;
 arrangementCount:number;
 arrangeable:boolean;
 locked:boolean;
 sameParent:boolean;
 convertibleShapes:boolean;
 ungroupableGroups:boolean;
 geometric?:boolean;
 booleanCombinable?:boolean;
 paths?:boolean;
 outlinable?:boolean;
 booleans?:boolean;
 attachable?:boolean;
 replaceableImage?:boolean;
 detachable?:boolean;
 maskable?:boolean;
 masked?:boolean;
}

/** 🧭️ Offers only commands supported by the selection's known structural preconditions. */
export function drawingSelectionActionAvailable(selection:DrawingSelectionActionEligibility,operation:string):boolean {
 if(operation==="unlockAll"||operation==="showAll")return true;
 if(operation==="invertSelection")return selection.complete;
 if(selection.count===0||!selection.complete)return false;
 if(operation==="lock")return !selection.locked;
 if(selection.locked)return false;
 switch(operation){
  case "toPath":return selection.convertibleShapes;
  case "hide":return true;
  case "joinPaths":return selection.geometric===true&&selection.arrangeable;
  case "combinePaths":return selection.geometric===true&&selection.arrangeable&&selection.count>=2;
  case "releaseCompound":case "cutPath":return selection.paths===true&&selection.arrangeable;
  case "outlineStroke":return selection.outlinable===true&&selection.arrangeable;
  case "offsetPath":return selection.geometric===true&&selection.arrangeable;
  case "combineBoolean":return selection.booleanCombinable===true&&selection.arrangeable&&selection.sameParent&&selection.count>=2;
  case "flattenBoolean":return selection.booleans===true&&selection.arrangeable;
  case "flipHorizontal":case "flipVertical":case "rotateLeft90":case "rotateRight90":return selection.arrangeable&&selection.arrangementCount>=1;
  case "ungroup":return selection.ungroupableGroups;
  case "makeClippingMask":return selection.maskable===true&&selection.sameParent;
  case "releaseClippingMask":return selection.masked===true;
  case "attachTextToPath":return selection.attachable===true;
  case "detachTextFromPath":return selection.detachable===true;
  case "alignLeft":case "alignCenter":case "alignRight":case "alignTop":case "alignMiddle":case "alignBottom":return selection.arrangeable&&selection.arrangementCount>=2;
  case "distributeHorizontal":case "distributeVertical":return selection.arrangeable&&selection.arrangementCount>=3;
  case "group":case "duplicate":case "delete":case "bringForward":case "sendBackward":case "bringToFront":case "sendToBack":return selection.sameParent;
  default:return false;
 }
}

const MENU_GROUPS=[
 ["duplicate","delete"],
 ["group","ungroup","makeClippingMask","releaseClippingMask","toPath","joinPaths","combinePaths","releaseCompound","attachTextToPath","detachTextFromPath"],
 ["bringToFront","bringForward","sendBackward","sendToBack"],
 ["flipHorizontal","flipVertical","rotateLeft90","rotateRight90"],
 ["alignLeft","alignCenter","alignRight","alignTop","alignMiddle","alignBottom","distributeHorizontal","distributeVertical"],
 ["lock","hide"],
 ["invertSelection","unlockAll","showAll"],
] as const;

/** 🖱️ The context menu's row groups for one target; `ownsSelection` says the target is the shown selection. */
export function drawingContextMenuGroups(selection:DrawingSelectionActionEligibility,ownsSelection:boolean):string[][]{
 const held=ownsSelection&&selection.count>0;
 const clipboard=[...(held?["copy"]:[]),...(held&&!selection.locked?["cut"]:[]),...(ownsSelection?["copyAsSvg","copyAsPng"]:[]),"paste","pasteInPlace",...(held?["pasteInFront","pasteBehind"]:[])];
 const image=held&&selection.replaceableImage===true&&!selection.locked&&selection.complete?["replaceImage"]:[];
 return [clipboard,image,...MENU_GROUPS.map(group=>group.filter(operation=>drawingSelectionActionAvailable(selection,operation)))].filter(group=>group.length>0);
}
