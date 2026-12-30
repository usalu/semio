import { guestCodecsSource } from "./guest-mount.mjs";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";
import { encodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { encodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { ACTOR_BYTE_PAGE_BYTES } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📃️page/🟦️.ts";
import { COMMAND_INGRESS_KINDS } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🧵️child/🧬️schema/🟦️.ts";
import { originalOperationWorkerSource } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";
import { pluginStagedGuestSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎚️staged-guest/🟦️.ts";
import { PLUGIN_HOST_IMPORT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";

const fixtureDirectory = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/🧪️exchange/", import.meta.url);

const source = [
  ["../../formats/tests/tender.json", "s.tender.tendering", "*"],
  ["gaeb-basic.x82", "s.tender.gaeb", "*"],
  ["onorm-basic.onlv", "s.tender.onorm", "*"],
  ["sia-basic.e1s", "s.tender.sia", "e1s"],
];
if (process.argv.includes("--profiles")) {
  const product = file => new URL("./🗑️generated/" + file,import.meta.url).href;
  for (const phase of ["x80","x81","x83","x85","x86","x87"])
    source.push([product("edited."+phase),"s.tender.gaeb",phase]);
  source.push([product("submit.crbx"),"s.tender.sia","*"],[product("edited.sia.zip"),"s.tender.sia","set"]);
}
const large = process.argv.includes("--large");
const largeDocuments = new Map();
if (large) {
  const { JSDOM } = await import("jsdom");
  const { readXml, writeXml } = await import("../../../../../../../✏️s/🔌️plugins/📑️tender/formats/xml.ts");
  const { readSia, writeSia } = await import("../../../../../../../✏️s/🔌️plugins/📑️tender/formats/sia.ts");
  const neutral = JSON.parse(readFileSync(new URL("../../formats/tests/tender.json", fixtureDirectory), "utf8"));
  const doc = { ...neutral, items: [neutral.items[0], ...Array.from({ length: 32 }, (_, index) => {
    const number = String(index + 1).padStart(3, "0");
    return { ...neutral.items[1], id: "position-" + number, code: "01." + number + "0", title: "Glazing panel " + number,
      description: "Install the glazed panel and verify the frame alignment.\nSeal all joints according to the glazing detail." };
  })] };
  const decodeXml = text => {
    const { window } = new JSDOM(text, { contentType: "text/xml" });
    try { return readXml(window.document.documentElement.outerHTML); }
    finally { window.close(); }
  };
  const documents = [
    ["large.tendering.json", "s.tender.tendering", "*", JSON.stringify(doc), JSON.parse],
    ["large.x82", "s.tender.gaeb", "*", writeXml(doc, "gaeb"), decodeXml],
    ["large.onlv", "s.tender.onorm", "*", writeXml(doc, "onorm"), decodeXml],
    ["large.e1s", "s.tender.sia", "e1s", writeSia(doc), readSia],
  ];
  for (const [file, kind, subset, text, decode] of documents) {
    const data = Buffer.from(text);
    const rows = decode(text).items.filter(row => row.kind === "item");
    if (data.length <= ACTOR_BYTE_PAGE_BYTES || rows.length !== 32 ||
        !rows.every((row, index) => row.title === doc.items[index + 1].title && row.quantity === 2.5 && row.price === 140.25)) {
      throw Error(file + " fixture failed the independent format readback (bytes " + data.length + ", rows " + rows.length + ")");
    }
    largeDocuments.set(file, data);
    source.push([file, kind, subset]);
  }
}
if (process.argv.includes("--thousand")) {
  const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/",import.meta.url);
  const fixture = JSON.parse(readFileSync(new URL("🧪️tests/native-large.json",tender),"utf8"));
  const {encode,decode} = await import(new URL("exchange.ts",tender));
  const bill = ({
  ...fixture.document,
  items: Array.from({ length: fixture.sectionCount }, (_, s) => {
    const sectionCode = String(s + 1).padStart(2, "0");
    const section = { ...fixture.section, id: "section-" + sectionCode, code: sectionCode };
    const positions = Array.from({ length: fixture.positionsPerSection }, (_, p) => {
      const code = sectionCode + "." + String(p + 1).padStart(3, "0");
      return { ...fixture.position, id: "position-" + code, code };
    });
    return [section, ...positions];
  }).flat(),
});

  for (const [format,kind,file] of [["tendering","s.tender.tendering","thousand.tendering.json"],["gaeb","s.tender.gaeb","thousand.x82"],["onorm","s.tender.onorm","thousand.onlv"],["sia","s.tender.sia","thousand.crbx"]]) {
    const data=Buffer.from(await encode(bill,format,false));
    const [opened]=await decode(data,file);
    if(opened.items.length!==bill.items.length||opened.items.at(-1).code!==fixture.expected.lastCode)throw Error(file);
    largeDocuments.set(file,data);
    source.push([file,kind,"*"]);
    console.error(file,data.length);
  }
}
const port = "artifact:native";
const quotas = Array.from(encodePackValue({}));
const selection = process.argv.find(arg => arg.startsWith("--fixture="))?.slice(10);
if (selection && !source.some(([file]) => file === selection)) throw Error(selection);
const commands = source.filter(([file]) => !selection || file === selection).map(([file, kind, subset]) => {
  const descriptor = Array.from(encodePackValue({ portId: port, kindId: kind, wire: { kind: "binary", format_kind: kind } }));
  const data = largeDocuments.get(file) ?? readFileSync(new URL(file, fixtureDirectory));
  const command = encodeAppCommand({ MediaIn: { seq: 1, port, descriptor, data: Array.from(data) } });
  const payload = file.endsWith(".json") ? { expected: JSON.parse(data.toString("utf8")) } : { data: data.toString("base64") };
  return { file: file.split("/").at(-1), appId: kind + "@1/" + subset + "#editor", kind, large: largeDocuments.has(file), ...payload, command: Buffer.from(command).toString("base64") };
});

/** 🧫️ Runs the shell's buffered natural-file route across the guest ABI. */
export async function openProbe() {
  const framework = new URL("../../../../../../../🧰️framework/🔨️modules/", import.meta.url);
  const statement = (names, path) => "export { " + names + " } from " + JSON.stringify(fileURLToPath(new URL(path, framework))) + ";";
  const codecs = await guestCodecsSource("openCodecs", [
    statement("encodeAppCommand", "🧾️app-channel/🎛️command-codec/🟦️.ts"),
    statement("decodeAppFrame", "🧾️app-channel/🎞️frame-codec/🟦️.ts"),
    statement("faultDisplayMessage", "🧾️app-channel/📋️report-decoders/🟦️.ts"),
    statement("decodePackValue", "🎁️packs/🟦️.ts"),
    statement("shellFrameBytes, scanTypedOperationPages", "🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts"),
  ].join("\n"));
  return `
{
${codecs}
${originalOperationWorkerSource()}
${pluginStagedGuestSource()}
const fixtureInputs = ${JSON.stringify(commands)};
const ingressKinds = ${JSON.stringify(COMMAND_INGRESS_KINDS)};
const fromBase64 = text => Uint8Array.from(atob(text), char => char.charCodeAt(0));
const decode = new TextDecoder();
const stringify = value => JSON.stringify(value, (_, field) => typeof field === "bigint" ? field.toString() : field);
const clock = () => actorHost.operationClockUs();
async function verifyFiles(fixtures) {
const naturalHost = createActorHost("tender-open-probe", 1n);
naturalHost.__bindOriginalClock(clock);
const naturalGuest = pluginStagedGuest(await factory.instantiate(compileCore, {
  ...naturalHost.__shortcutImports(factory.wasiImports), ${JSON.stringify(PLUGIN_HOST_IMPORT)}: naturalHost,
}));
const source = new OriginalOperationSource({
  operation: 1n, generation: 1n, grant: ORIGINAL_SELF_ISSUED_GRANT,
  maximumElapsedUs: 300000000n, fuel: Number.MAX_SAFE_INTEGER,
}, clock);
async function cross(call, poll = false) {
  source.requireStock();
  const turn = source.issue();
  if (poll) naturalHost.__checkoutOriginal(turn);
  try {
    const result = await call(originalContextBudgetWit(turn));
    const receipt = poll ? result.retainedReceipt : result;
    source.receive(originalReceiptFromWit(receipt, receipt.workUnitsSpent));
    if (optionValue(result.refusal) !== undefined) throw Error("Tender guest refusal " + stringify(result.refusal));
    if (result.status?.tag === "faulted") throw Error("Tender guest fault " + decode.decode(result.status.val));
    return result;
  } catch (error) {
    throw Error(naturalHost.__takeActorFault() ?? stringify(error.payload ?? String(error)), { cause: error });
  } finally {
    if (poll) naturalHost.__returnOriginal(turn);
  }
}
let context;
for (let index = 0; index < 64 && !context?.ready; index++) {
  context = await cross(slice => naturalGuest.reactor.admitActorContext(slice));
}
if (!context?.ready) throw Error("Tender guest context was not admitted");
async function naturalPoll(event, page) {
  const wire = actorInputWire.encode({
    operation: "poll", events: (Array.isArray(event) ? event : event ? [event] : []).map(value => actorInputWire.event(value)),
    shape: { maxEffects: 64, maxPatchBytes: 1048576, maxFrames: 64 },
  });
  const result = await cross(slice => naturalGuest.reactor.admitActorInput(wire, slice));
  if (!result.ready) throw Error("Tender guest input not admitted");
  if (page) await naturalGuest.reactor.stageCommandPage(page.cursor, page.bytes);
  return cross(slice => naturalGuest.reactor.poll(slice), true);
}
const held = new Map();
function consumeEffects(result, instance, frames, loads, jobs, acknowledgements) {
  const operation = openCodecs.scanTypedOperationPages(result.effects);
  if (operation.faults.length > 0) throw Error(operation.faults.join("\\n"));
  acknowledgements.push(...operation.acknowledgements.map(({ kind, payload }) =>
    ({ tag: kind, val: { ...payload, payload: Uint8Array.from(payload.payload) } })));
  for (const effect of operation.kept) {
    const frame = openCodecs.shellFrameBytes(effect, instance);
    if (frame) {
      const decoded = openCodecs.decodeAppFrame(frame);
      if (decoded.Error) throw Error(openCodecs.faultDisplayMessage(decoded.Error.fault, openCodecs.decodePackValue));
      frames.push(decoded);
    } else if ((effect.tag === "load-document" || effect.tag === "load-operation-document")) {
      loads.push(effect.val);
    } else if (effect.tag === "spawn-job") {
      jobs.push(effect.val);
    }
  }
}
async function settleJob(job) {
  await originalSourceJob(source, () => {}, originalJobWallUs(), funds => funds.start(naturalGuest, job.job, job.kind, job.input));
  for (let index = 0; index < 4096; index++) {
    const outcome = await originalSourceJob(source, () => {}, 250000n, funds => funds.step(naturalGuest.jobs, job.job, { held }));
    if (outcome.status === "running") continue;
    if (outcome.status !== "done") throw Error("Tender guest import job failed " + decode.decode(outcome.value));
    return naturalPoll({ tag: "job-completed", val: { job: job.job, outcome: { tag: "ok", val: outcome.value } } });
  }
  throw Error("Tender guest import job did not finish");
}
async function runCommand(bytes, instance, seq) {
  const pageSize = ${ACTOR_BYTE_PAGE_BYTES};
  const pageCount = Math.ceil(bytes.length / pageSize);
  const cursor = { owner: BigInt(instance), generation: 1n, commandIndex: 0, commandCount: 1,
    instance, seq: BigInt(seq), kind: bytes[0], pageCount, itemCount: 0, metadata: 0 };
  const page = pageIndex => ({ cursor: { ...cursor, pageIndex }, bytes: bytes.subarray(pageIndex * pageSize, (pageIndex + 1) * pageSize) });
  let pageIndex = 0;
  let stage = page(0);
  const frames = [], loads = [], jobs = [], acknowledgements = [];
  for (let index = 0; index < pageCount * 16 + 4096; index++) {
    const event = acknowledgements.shift();
    const result = await naturalPoll(event, event ? undefined : stage);
    const ingress = result.commandIngress;
    consumeEffects(result, instance, frames, loads, jobs, acknowledgements);
    const ingressKind = ingressKinds[ingress.kind];
    if (index % 512 === 511) console.log("Tender progress", instance, seq, index, pageIndex, pageCount, ingressKind, result.status.tag, acknowledgements.length, jobs.length);
    if (ingressKind === "fault") {
      const detail = openCodecs.faultDisplayMessage([...ingress.fault], openCodecs.decodePackValue);
      throw Error("Tender command fault " + detail);
    }
    if (ingressKind === "page-accepted" || ingressKind === "backpressure" || ingressKind === "command-complete") {
      const expectedIndex = ingressKind === "command-complete" ? pageCount : pageIndex;
      if (Object.entries({ ...cursor, pageIndex: expectedIndex }).some(([name, value]) => ingress.cursor?.[name] !== value)) {
        throw Error("Tender command returned a foreign cursor " + stringify(ingress.cursor));
      }
    }
    if (ingressKind === "command-complete") {
      if (pageIndex < pageCount - 1) throw Error("Tender command completed before its final page was staged");
      let moreWork = result.status.tag === "more-work";
      for (let turn = 0; turn < 4096; turn++) {
        const event = acknowledgements.shift();
        let settled;
        if (event) {
          settled = await naturalPoll(event);
        } else if (jobs.length > 0) {
          settled = await settleJob(jobs.shift());
        } else if (moreWork) {
          settled = await naturalPoll();
        } else {
          return { frames, loads };
        }
        consumeEffects(settled, instance, frames, loads, jobs, acknowledgements);
        moreWork = settled.status.tag === "more-work";
      }
      throw Error("Tender guest could not retire its command or jobs");
    }
    if (event) continue;
    if (ingressKind === "page-accepted") pageIndex++;
    if (ingressKind !== "backpressure" && ingressKind !== "page-accepted") stage = undefined;
    else stage = pageIndex < pageCount ? page(pageIndex) : undefined;
  }
  throw Error("Tender command did not complete " + seq);
}
const largeFailures = [];
for (const [index, fixture] of fixtures.entries()) {
  const instance = 101 + index;
  const open = {
    tag: "instance-open", val: {
      instance, purpose: { tag: "ordinary" }, activationGeneration: 1n, requestSequence: BigInt(2 * index + 1),
      appId: fixture.appId, actor: "local", config: new Uint8Array(), assets: [], capabilities: [],
      quotas: Uint8Array.from(${JSON.stringify(quotas)}),
    },
  };
  let result = await naturalPoll(open);
  for (let turn = 0; turn < 64 && !optionValue(result.lifecycleReceipt); turn++) result = await naturalPoll();
  const receipt = optionValue(result.lifecycleReceipt);
  if (receipt?.tag !== "captured" || receipt.val.lifetime.instanceId !== instance ||
      receipt.val.lifetime.activationGeneration !== 1n || receipt.val.requestSequence !== BigInt(2 * index + 1)) {
    throw Error(fixture.file + " was not mounted " + stringify(receipt));
  }
  await naturalPoll({ tag: "instance-lifecycle-ack", val: receipt });
  if(fixture.data)fixture.original=fromBase64(fixture.data);
  const input = fromBase64(fixture.command);
  let imported;
  try {
    imported = await runCommand(input, instance, 1);
  } catch (error) {
    if (!fixture.large) throw error;
    largeFailures.push(fixture.file + " (" + Math.ceil(input.length / ${ACTOR_BYTE_PAGE_BYTES}) + " command pages): " + error.message);
    continue;
  }
  let seq = 2;
  const call = command => runCommand(openCodecs.encodeAppCommand(command), instance, seq++).then(result => result.frames);
  let load = imported.frames.find(frame => frame.DocumentArchiveLoad)?.DocumentArchiveLoad?.status;
  if (imported.loads.length > 1 || (load && imported.loads.length > 0)) throw Error(fixture.file + " has conflicting load receipts");
  if (!load && imported.loads.length === 1) {
    const { docPack, spr, origin } = imported.loads[0];
    if (origin && origin.receiver !== instance) throw Error(fixture.file + " load belongs to a different guest instance");
    const frames = await call({ LoadDocumentArchive: { seq, archive: { parent_pack: [...docPack], parent_spr: [...spr], members: [] } } });
    load = frames.find(frame => frame.DocumentArchiveLoad)?.DocumentArchiveLoad?.status;
    if (!load && !frames.some(frame => frame.Done)) throw Error(fixture.file + " load receipt missing");
  }
  if (load) {
    let status = load;
    for (let turn = 0; turn < 4096 && (status.state === "pending" || status.state === "running"); turn++) {
      const frames = await call({ PollDocumentArchiveLoad: { seq, operation: load.operation } });
      status = frames.find(frame => frame.DocumentArchiveLoad)?.DocumentArchiveLoad?.status;
      if (!status || status.operation !== load.operation) throw Error(fixture.file + " archive receipt missing");
    }
    if (status.state !== "ready") throw Error(fixture.file + " archive did not load " + stringify(status));
    const ack = seq;
    const frames = await call({ AcknowledgeDocumentArchiveLoad: { seq, operation: load.operation } });
    if (!frames.some(frame => frame.Done?.in_reply_to === ack)) throw Error(fixture.file + " archive acknowledgement missing");
  } else if (!imported.frames.some(frame => frame.Done?.in_reply_to === 1)) {
    throw Error(fixture.file + " did not return Done for natural import " + stringify(imported.frames.map(Object.keys)));
  }
  const exportSeq = seq;
  const exported = await call({ MediaOut: { seq, port: ${JSON.stringify(port)}, request: [] } });
  const media = exported.find(frame => frame.Media)?.Media;
  if (media?.in_reply_to !== exportSeq || media.port !== ${JSON.stringify(port)}) throw Error(fixture.file + " has no natural export");
  const descriptor = openCodecs.decodePackValue(Uint8Array.from(media.descriptor));
  if (descriptor.portId !== media.port || descriptor.kindId !== fixture.kind ||
      descriptor.wire?.kind !== "binary" || descriptor.wire.format_kind !== fixture.kind) {
    throw Error(fixture.file + " has the wrong natural export format");
  }
  const actual = Uint8Array.from(media.data);
  if (fixture.expected) {
    const orderKeys = (_key, value) => value && typeof value === "object" && !Array.isArray(value)
      ? Object.fromEntries(Object.keys(value).sort().map(key => [key, value[key]])) : value;
    if (JSON.stringify(JSON.parse(decode.decode(actual)), orderKeys) !== JSON.stringify(fixture.expected, orderKeys)) {
      throw Error(fixture.file + " natural export differs from the original bill: " + decode.decode(actual).slice(0, 2048));
    }
  } else if (actual.length !== Math.floor(fixture.data.replace(/=+$/, "").length * 3 / 4) || !actual.every((byte, i) => byte === fixture.original[i])) {
    throw Error(fixture.file + " natural export differs from source bytes");
  }
  if (!${process.argv.includes("--retain-open")}) {
    const requestSequence = BigInt(2 * index + 2);
    let closing = await naturalPoll({ tag: "instance-close", val: { lifetime: receipt.val.lifetime, requestSequence } });
    for (let turn = 0; turn < 256 && !optionValue(closing.lifecycleReceipt); turn++) closing = await naturalPoll();
    const accepted = optionValue(closing.lifecycleReceipt);
    if (accepted?.tag !== "accepted" || accepted.val.requestSequence !== requestSequence || accepted.val.lifetime.instanceId !== instance)
      throw Error(fixture.file + " close mismatch " + stringify(accepted));
    const pending = [];
    function closeAcks(result) {
      consumeEffects(result, instance, [], [], [], pending);
      return pending.splice(0);
    }
    closing = await naturalPoll([{ tag: "instance-lifecycle-ack", val: accepted }, ...closeAcks(closing)]);
    for (let turn = 0; turn < 4096 && optionValue(closing.lifecycleReceipt)?.tag !== "retired"; turn++)
      closing = await naturalPoll(closeAcks(closing));
    const retired = optionValue(closing.lifecycleReceipt);
    if (retired?.tag !== "retired" || retired.val.requestSequence !== requestSequence ||
        retired.val.lifetime.instanceId !== instance || retired.val.lifetime.guestLifetime !== receipt.val.lifetime.guestLifetime)
      throw Error(fixture.file + " retirement mismatch " + stringify(retired));
    closing = await naturalPoll({ tag: "instance-lifecycle-ack", val: retired });
    for (let turn = 0; turn < 256 && (optionValue(closing.lifecycleReceipt) || closing.status.tag === "more-work"); turn++) closing = await naturalPoll();
    if (optionValue(closing.lifecycleReceipt)) throw Error(fixture.file + " retirement not acknowledged");
  }
  console.error("Guest natural file round-trip passed", fixture.file, actual.byteLength, Math.ceil(input.length / ${ACTOR_BYTE_PAGE_BYTES}), "command pages");
}
if (largeFailures.length) throw Error("Tender large natural imports failed:\\n" + largeFailures.join("\\n"));
}
if (${process.argv.includes("--retain-open")}) await verifyFiles(fixtureInputs);
else for (const fixture of fixtureInputs) await verifyFiles([fixture]);
}
`;
}
