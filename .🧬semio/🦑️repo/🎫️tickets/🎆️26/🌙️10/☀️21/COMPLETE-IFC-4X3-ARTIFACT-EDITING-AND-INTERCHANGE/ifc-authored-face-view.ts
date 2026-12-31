/** 🖼️ Models a separate incomplete-face presentation, without issuing geometric authority. */
import contract from "./ifc-authored-face-view-cases.json";
interface Candidate {
  source:string;
  product:string;
  item:string;
  face:string;
  faceCertified:boolean;
  placementAuthorized:boolean;
  styleAuthorized:boolean;
  current:boolean;
  cancelled:boolean;
}
/** 🚦 Illustrates the admission conditions; callers must supply independently verified evidence. */
export function authoredFacePresentation(candidate:Candidate) {
  if(candidate.source!==contract.source||candidate.product!==contract.product||candidate.item!==contract.item||candidate.face!==contract.face||candidate.faceCertified!==true||candidate.placementAuthorized!==true||candidate.styleAuthorized!==true||candidate.current!==true||candidate.cancelled!==false)return undefined;
  return Object.freeze({mode:contract.mode,solid:contract.solid,trim:contract.trim,product:contract.product,item:contract.item,face:contract.face,labels:Object.freeze({...contract.labels}),selectable:false,measurable:false,exportable:false});
}
