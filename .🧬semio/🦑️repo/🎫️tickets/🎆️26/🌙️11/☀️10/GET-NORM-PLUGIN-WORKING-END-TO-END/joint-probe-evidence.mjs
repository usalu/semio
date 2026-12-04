/** 🔎️ Keeps joint-workflow failure evidence bounded for the replay log. */
export function jointProbeFailureV1({error,faults,requests,url,body}) {
  const clip = value => String(value).slice(0, 1000);
  return {error:clip(error),url:clip(url),body:clip(body),faults:faults.slice(0,16).map(clip),failedRequests:requests.slice(0,16).map(clip)};
}
