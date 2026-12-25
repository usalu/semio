/** 🧭️ A semantic selection address shared by block-list renderers. */
export type BlockListSelectionTarget = {readonly granularity:string;readonly id:string};
/** 🏷️ One localized marker on a block, such as a visibility condition. */
export type BlockListBadge = {readonly id:string;readonly label:string;readonly iconId?:string};
/** 🎛️ The controls a block preview can draw without knowing the domain. */
export const BLOCK_LIST_PREVIEW_CONTROLS = ["line","paragraph","number","choice","choices","menu","toggle","slider","date","time","color","file","scale","media","signature","grid"] as const;
/** 🖼️ A non-interactive picture of what one block asks for. */
export type BlockListPreview = {readonly control:(typeof BLOCK_LIST_PREVIEW_CONTROLS)[number];readonly options?:readonly string[];readonly placeholder?:string};
/** 🎮️ The optional host events a plugin maps; the host offers only what is named. */
export const BLOCK_LIST_COMMANDS = ["renameBlock","renameStep","removeBlocks","moveBlocks","duplicateBlocks","duplicateStep","copyBlocks","cutBlocks","pasteBlocks","addBlockAt","clipboard"] as const;
export type BlockListCommand = (typeof BLOCK_LIST_COMMANDS)[number];
/** 🧱️ The renderer projection of one domain block. */
export type BlockListBlock = {readonly id:string;readonly label:string;readonly kind:string;readonly description?:string;readonly target?:BlockListSelectionTarget;readonly required?:boolean;readonly badges?:readonly BlockListBadge[];readonly preview?:BlockListPreview};
/** 🪜️ One ordered section with its directly owned block records. */
export type BlockListStep = {readonly id:string;readonly title:string;readonly description?:string;readonly blocks:readonly BlockListBlock[];readonly target?:BlockListSelectionTarget;readonly blockOffset?:number;readonly blockCount?:number};
/** 🎨️ One insertable block kind with its presentation identity. */
export type BlockListPaletteEntry = {readonly blockKind:string;readonly label:string;readonly iconId:string;readonly group?:string};
/** 🎬️ A typed block-list presentation without embedded serialized documents. */
export type BlockListScene = {readonly steps:readonly BlockListStep[];readonly palette:readonly BlockListPaletteEntry[];readonly domainId?:string;readonly selectedId?:string;readonly draggingId?:string;readonly selectedIds?:readonly string[];readonly commands?:readonly BlockListCommand[];readonly rowExtent?:number;readonly selectedCount?:number};
/** 🪟️ Rows a plugin delivers before the host has asked for a range. */
export const BLOCK_LIST_WINDOW_ROWS = 60;
/** 🪟️ The block slice of every step inside one row range; a row space holds each step header followed by its blocks. */
export function blockListWindowSlicesV1(blockCounts:readonly number[],first:number,count:number):readonly (readonly [offset:number,length:number])[] {
 let base=0;
 return blockCounts.map(blocks=>{const start=base+1;base=start+blocks;const from=Math.max(first,start),to=Math.min(first+count,base);return from<to?[from-start,to-from] as const:[0,0] as const;});
}
/** 🎯️ Selects the current section, the selected block's parent, or the first section. */
export function blockListPaletteTargetStepIdV1(steps:readonly BlockListStep[],selectedId?:string):string|undefined {
 if(selectedId){const section=steps.find(step=>step.id===selectedId);if(section)return section.id;const parent=steps.find(step=>step.blocks.some(block=>block.id===selectedId));if(parent)return parent.id;}
 return steps[0]?.id;
}
