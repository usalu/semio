import {OWNED_JOINED_SERVE_NONCE_ENV_V1,readOwnedJoinedServeReceiptV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";

/** 🧾️ Private Hub binding used only by the retained renderer's actual child launch. */
export type RetainedRendererJoinV1=Readonly<{hubOrigin:string;secret:string}>;

/** 🔒️ Projects a canonical local Hub and its one-use private listener secret. */
export function retainedRendererJoinEnvironmentV1(join:RetainedRendererJoinV1):Readonly<Record<string,string>>{
  const url=new URL(join.hubOrigin);
  if(url.hostname!=="127.0.0.1"||url.protocol!=="http:"||!url.port||url.origin!==join.hubOrigin||!/^[a-f0-9]{32}$/u.test(join.secret))throw Error("Exact private retained renderer join required");
  return Object.freeze({S_LOCAL_ONLY:"0",S_HUB_URL:url.origin,[OWNED_JOINED_SERVE_NONCE_ENV_V1]:join.secret});
}

/** 🔎️ Challenges the already authenticated renderer port and checks its resolved Hub proxy. */
export async function checkRetainedRendererJoinV1(port:number,variant:string,join:RetainedRendererJoinV1,signal:AbortSignal):Promise<void>{
  signal.throwIfAborted();
  if(!Number.isInteger(port)||port<1||port>65535)throw Error("Exact retained renderer listener required");
  retainedRendererJoinEnvironmentV1(join);
  const answer=await readOwnedJoinedServeReceiptV1("http://127.0.0.1:"+port+"/",join.secret,signal);
  signal.throwIfAborted();
  if(answer.hubUrl!==join.hubOrigin||answer.variant!==variant||answer.renderer!=="react"||answer.profile!=="prototype")throw Error("Retained renderer joined the wrong Hub or selection");
}
