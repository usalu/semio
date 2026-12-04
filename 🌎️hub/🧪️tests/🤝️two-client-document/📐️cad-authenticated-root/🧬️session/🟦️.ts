/** 🔐️ Match the server-issued Session actor to the authorized socket grant. */
export function cadSessionActorMatchesV1(frame:unknown,actor:string):boolean{
 if(typeof frame!=="object"||frame===null||!("Session" in frame))return false;
 const session=frame.Session;
 return typeof session==="object"&&session!==null&&"actor" in session&&session.actor===actor;
}
