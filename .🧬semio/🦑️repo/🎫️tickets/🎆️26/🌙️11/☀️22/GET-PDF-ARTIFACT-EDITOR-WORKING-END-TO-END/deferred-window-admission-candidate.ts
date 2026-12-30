export type TargetOwner=Readonly<{instance:string;mount:string;document:string;window:string;kind:string;life:string}>;
export type WindowView=Readonly<{windowId?:string;activeWindowKindId?:string;activeUtilityId?:string;activeUtilityByWindowId?:Readonly<Record<string,string|null>>;windowInstances?:readonly {id:string;windowKindId:string}[]}>;
export type Project=(view:WindowView,id:string)=>WindowView|undefined;
const fields=['instance','mount','document','window','kind','life'] as const;
function matches(captured:TargetOwner|null|undefined,live:TargetOwner|null|undefined):boolean {
 return !!captured&&!!live&&fields.every(key=>typeof captured[key]==='string'&&captured[key].length>0&&captured[key]===live[key]);
}
function bound(owner:TargetOwner,view:WindowView):boolean {
 const rows=(view.windowInstances??[]).filter(row=>row.id===owner.window);
 const utility=view.activeUtilityByWindowId?.[owner.window]??undefined;
 return rows.length===1&&rows[0]!.windowKindId===owner.kind&&view.windowId===owner.window&&view.activeWindowKindId===owner.kind&&view.activeUtilityId===utility;
}
export function prepare(captured:TargetOwner,live:TargetOwner|null,view:WindowView,project:Project):WindowView|undefined {
 if(!matches(captured,live))return;
 const rows=(view.windowInstances??[]).filter(row=>row.id===captured.window);
 if(rows.length!==1||rows[0]!.windowKindId!==captured.kind)return;
 const projected=project(view,captured.window);
 return projected&&bound(captured,projected)?projected:undefined;
}
export function admit(captured:TargetOwner,live:TargetOwner|null,view:WindowView,address:{windowInstanceId:string;windowKindId:string}):boolean {
 return matches(captured,live)&&address.windowInstanceId===captured.window&&address.windowKindId===captured.kind&&bound(captured,view);
}
