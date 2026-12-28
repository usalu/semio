import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import type { IncomingMessage, ServerResponse } from "node:http";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "@semio-tech/process/routing";
import { requireReceivedPlaygroundCutControlV1, type PlaygroundSourceCutV1 } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import { readReceivedCutScopedPluginRosterV1,readScopedPluginRosterV1 } from "../../../../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/📇️live-catalog/👓️.ts";
import { admitWgpuHubDiscoveryScopeV1 } from "../../🌐️browser-host/📇️hub-discovery/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1} from "../../../../../../🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";

export const WGPU_ISSUED_SCOPE_PATH_V1 = schema.$defs.Policy.const.endpoint;
export type WgpuIssuedScopeV1 = Readonly<{revision:string;pluginIds:readonly string[]}>;

/** 🧭️ Canonicalizes a dedicated Hub scope origin. */
export function wgpuHubScopeOriginV1(value: string): string | undefined {
  try {
    const url = new URL(value);
    if (value !== url.origin && value !== url.origin + "/") return;
    if (url.protocol === "https:" || (url.protocol === "http:" && ["127.0.0.1", "[::1]", "localhost"].includes(url.hostname))) return url.origin;
  } catch { return; }
}

/** 🪢️ Retains the configured live Hub origin when its readiness probe fails. */
export function explicitLiveWgpuHubOriginV1(value: string | undefined, localOnly: boolean, prepared: boolean): string | undefined {
  if (value !== undefined && !localOnly && !prepared) return wgpuHubScopeOriginV1(value);
}

/** 🎫️ Holds exactly the received cut and its verified session projection for one server. */
export async function receivedWgpuScopeReaderV1(invocation:ScriptInvocation,variant:string,cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,signal?:AbortSignal):Promise<(signal:AbortSignal)=>Promise<WgpuIssuedScopeV1>> {
  requireReceivedPlaygroundCutControlV1(invocation,cut,control);
  const roster=await readReceivedCutScopedPluginRosterV1(invocation,variant,cut,control,signal);
  const scope=Object.freeze({revision:roster.revision,pluginIds:admitWgpuHubDiscoveryScopeV1({pluginIds:roster.plugins.map(row=>row.pluginId)}).pluginIds});
  return async signal=>{signal.throwIfAborted();requireReceivedPlaygroundCutControlV1(invocation,cut,control);control.signal.throwIfAborted();return scope;};
}

/** 🎮️ Reopens the current verified live session for each request under its issued server control. */
export function liveWgpuScopeReaderV1(workspace:string,invocation:ScriptInvocation,variant:string,control:ResourceLeaseControl):(signal:AbortSignal)=>Promise<WgpuIssuedScopeV1> {
  requireIssuedResourceControlInvocationV1(control,invocation);
  control.signal.throwIfAborted();
  let inFlight=0;
  return async(request:AbortSignal):Promise<WgpuIssuedScopeV1>=>{
    request.throwIfAborted();requireIssuedResourceControlInvocationV1(control,invocation);control.signal.throwIfAborted();
    if(inFlight>=schema.$defs.Policy.const.maximumConcurrentReads)throw Error("WGPU scope reader busy");
    inFlight++;
    try{
      const bounded=AbortSignal.any([request,AbortSignal.timeout(schema.$defs.Policy.const.maximumReadMilliseconds)]);
      const roster=await withRequestedIssuedResourceControlV1(control,0,child=>readScopedPluginRosterV1(workspace,invocation,variant,child),bounded);
      bounded.throwIfAborted();requireIssuedResourceControlInvocationV1(control,invocation);control.signal.throwIfAborted();
      return Object.freeze({revision:roster.revision,pluginIds:admitWgpuHubDiscoveryScopeV1({pluginIds:roster.plugins.map(row=>row.pluginId)}).pluginIds});
    }finally{inFlight--;}
  };
}

function requestOrigin(request: IncomingMessage, fixed: URL, allowForwardedLoopback: boolean): string | undefined {
  const host = request.headers.host;
  if (!host) return;
  let origin = fixed.origin;
  if (allowForwardedLoopback) {
    const peer = request.socket.remoteAddress;
    if (peer !== "127.0.0.1" && peer !== "::1" && peer !== "::ffff:127.0.0.1") return;
    try {
      const forwarded = new URL("http://" + host);
      if (forwarded.host !== host || !forwarded.port || !["127.0.0.1", "[::1]", "localhost"].includes(forwarded.hostname)) return;
      origin = forwarded.origin;
    } catch { return; }
  } else if (host !== fixed.host) return;
  const supplied = request.headers.origin;
  const site = request.headers["sec-fetch-site"];
  if ((supplied !== undefined && supplied !== origin) || (site !== undefined && site !== "same-origin" && site !== "none")) return;
  return origin;
}

/** 🚪️ Runs an issued scope and fixed Hub proxy within the owning Vite server. */
export function issuedWgpuScopePluginV1(
  uiOrigin: string,
  hubOrigin: string,
  readScope: (signal: AbortSignal) => Promise<WgpuIssuedScopeV1>,
  proxy: (request: Request) => Promise<Response | undefined>,
  lifetime: AbortSignal,
  allowForwardedLoopback = false,
) {
  const origin = new URL(uiOrigin);
  if (origin.origin !== uiOrigin || origin.protocol !== "http:" || origin.hostname !== "127.0.0.1") throw Error("issued WGPU loopback origin required");
  return {
    name: "semio-wgpu-issued-plugin-scope",
    enforce: "pre" as const,
    transformIndexHtml() {
      const policy = schema.$defs.Policy.const;
      return [
        {tag: "meta", attrs: {name: policy.metaName, content: policy.metaValue}, injectTo: "head" as const},
        {tag: "meta", attrs: {name: policy.originMetaName, content: hubOrigin}, injectTo: "head" as const},
      ];
    },
    configureServer(server: {middlewares: {use: (handler: (request: IncomingMessage, response: ServerResponse, next: () => void) => void) => void}}) {
      server.middlewares.use((request, response, next) => {
        const path = request.url ?? "";
        const pathname = path.split("?", 1)[0]!;
        if (pathname !== WGPU_ISSUED_SCOPE_PATH_V1 && pathname !== SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 && !pathname.startsWith(SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 + "/")) return next();
        const abort = new AbortController();
        const signal = AbortSignal.any([abort.signal, lifetime]);
        const cancel = () => abort.abort();
        request.once("aborted", cancel);
        response.once("close", cancel);
        void (async () => {
          if (path.includes("?") || !requestOrigin(request, origin, allowForwardedLoopback)) return new Response(null, {status: 404});
          if (path === WGPU_ISSUED_SCOPE_PATH_V1) {
            if (request.method !== "GET") return new Response(null, {status: 405});
            const scope = await readScope(signal);
            signal.throwIfAborted();
            return Response.json({...scope, hubOrigin}, {headers: {"cache-control": "no-store", "x-content-type-options": "nosniff"}});
          }
          return await proxy(new Request(uiOrigin + path, {method: request.method ?? "GET", signal})) ?? new Response(null, {status: 404});
        })().then(async result => {
          signal.throwIfAborted();
          if (response.destroyed) return;
          response.writeHead(result.status, Object.fromEntries(result.headers));
          if (result.body) await pipeline(Readable.fromWeb(result.body as never), response, {signal});
          else response.end();
        }).catch(() => {
          if (!response.headersSent && !response.destroyed) {
            response.writeHead(503);
            response.end();
          } else response.destroy();
        }).finally(() => {
          request.off("aborted", cancel);
          response.off("close", cancel);
        });
      });
    },
  };
}
