/** 🔒️ Classifies destination and method without retaining URLs, paths, queries, headers or bodies. */
export function classifyRequest(origin, rawUrl, method, channel = "request") {
  let allowed, target;
  try { allowed = new URL(origin); target = new URL(rawUrl); }
  catch { return { destination:"invalid", action:"unsafe" }; }
  if (allowed.protocol !== "http:" || allowed.hostname !== "127.0.0.1" || !allowed.port || allowed.username || allowed.password || allowed.pathname !== "/" || allowed.search || allowed.hash) throw Error("Exact loopback origin required");
  if (target.username || target.password) return { destination:"invalid", action:"unsafe" };
  if (["data:","blob:","about:"].includes(target.protocol)) return { destination:"local-resource", action:channel === "request" ? "safe" : "unsafe" };
  if (!["http:","https:","ws:","wss:"].includes(target.protocol)) return { destination:"invalid", action:"unsafe" };
  const equivalent = target.protocol === "ws:" ? "http:" : target.protocol === "wss:" ? "https:" : target.protocol;
  const same = equivalent === allowed.protocol && target.hostname === allowed.hostname && target.port === allowed.port;
  const hostname = target.hostname.toLowerCase();
  const loopback = hostname === "localhost" || hostname === "[::1]" || /^127(?:\.[0-9]{1,3}){3}$/.test(hostname);
  const destination = same ? "site" : loopback ? "other-loopback" : "external";
  const safe = channel === "request" && (method === "GET" || method === "HEAD");
  return { destination, action:safe ? "safe" : "unsafe" };
}
