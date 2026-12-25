/** 🕰️ The gateway's history tools against a live hub: one agent edits an approved feature, both agents read the approval and the edit,
 * and only the edit's author may withdraw and restore it. A conflict needs two writers that have not seen each other, which two
 * connected processes cannot be made to do on demand; that path is covered by the replica test of the workspace. Runs inside the GIS map process scenario, which owns the hub, the credentials and both MCP children.
 * @see ../🕹️gis-map-process/🟦️.ts */
import { readFileSync } from "node:fs";
import { callGisMapProcessMcp, type GisMapProcessMcpClientV1 } from "../🎮️gis-map-process-support/🟦️.ts";

type Step = Readonly<{ name: string; actor: "a" | "b"; tool: string; arguments: Record<string, unknown>; expect: Readonly<{ listsApproval?: boolean; listsEdit?: boolean; openConflicts?: number; changed?: boolean; reason?: string }> }>;

const PROPAGATION_DEADLINE_MS = 30_000;

/** 🔁️ Plays the fixture's steps; a step whose expectation depends on the other actor's edit is repeated until the hub has relayed it. */
export async function proveGatewayHistoryOverHub(clients: Readonly<{ a: GisMapProcessMcpClientV1; b: GisMapProcessMcpClientV1 }>, documentId: string, mutationId: string, jobId: string): Promise<void> {
  const { edit, steps } = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as { edit: Readonly<{ command: string; input: Record<string, unknown>; locale: string }>; steps: readonly Step[] };
  const call = async (actor: "a" | "b", name: string, input: Record<string, unknown>): Promise<Record<string, any>> => {
    const response = await callGisMapProcessMcp(clients[actor], "tools/call", { name, arguments: input });
    if (response.result?.isError !== false) throw new Error(`gateway history over the hub: ${name}: ${JSON.stringify(response.result?.structuredContent ?? response.error)}`);
    return response.result.structuredContent;
  };
  const opened = await call("a", "artifact_open", { artifactId: documentId });
  const { pluginId, appId } = opened.sessionDocument;
  const prepared = await call("a", "action_prepare", { capabilityId: `${pluginId}.${appId}.cmd.${edit.command}`, target: { artifactRef: documentId, pluginId, appId }, input: { ...edit.input, featureId: `inference-${jobId}` }, context: { locale: edit.locale, terminology: "native" } });
  const invoked = await call("a", "action_invoke", { preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision });
  if (invoked.status !== "SUCCEEDED") throw new Error("gateway history over the hub: the edit did not commit");
  const editId = (await call("a", "history_get", { artifactRef: documentId })).untrusted.content.entries.map((entry: any) => entry.editId).find((id: string) => id !== mutationId);
  for (const step of steps) {
    const deadline = Date.now() + PROPAGATION_DEADLINE_MS;
    for (;;) {
      const response = await callGisMapProcessMcp(clients[step.actor], "tools/call", { name: step.tool, arguments: { artifactRef: documentId, ...step.arguments } });
      const output = response.result?.structuredContent;
      const content = output?.untrusted?.content;
      const observed = {
        listsApproval: content?.entries?.some((entry: any) => entry.editId === mutationId),
        listsEdit: content?.entries?.some((entry: any) => entry.editId === editId),
        openConflicts: content?.facets?.conflicts?.value?.filter((conflict: any) => conflict.status === "open").length,
        changed: output?.changed,
        reason: output?.reason?.code,
      };
      const met = response.result?.isError === false && Object.entries(step.expect).every(([key, value]) => observed[key as keyof typeof observed] === value);
      if (met) break;
      if (step.tool === "history_apply" || Date.now() >= deadline) throw new Error(`gateway history over the hub: ${step.name}: ${JSON.stringify(observed)}`);
      await Bun.sleep(100);
    }
  }
}
