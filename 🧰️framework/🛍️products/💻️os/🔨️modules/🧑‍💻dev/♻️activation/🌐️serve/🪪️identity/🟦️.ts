/** 🪪️ Matches a received serve to the authenticated original playground selection. */
export function receivedServeSelectionV1(request:Readonly<{variant:string;renderer:string;profile:string;sourceCut?:boolean}>|null,args:readonly string[],mode:string):boolean{
 return request?.sourceCut===true&&request.variant===args[0]&&request.renderer==="react"&&request.renderer===args[1]&&request.profile===args[2]&&request.profile===mode;
}
