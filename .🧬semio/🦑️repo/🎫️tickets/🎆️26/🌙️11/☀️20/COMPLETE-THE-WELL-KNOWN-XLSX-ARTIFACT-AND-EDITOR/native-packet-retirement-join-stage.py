from pathlib import Path
import hashlib
import json

root = Path(__file__).parent / "🗑️generated" / "ingress-payload-close"
entries = []

def edit(source, target, changes):
    prior = (root / source).read_bytes()
    text = prior.decode()
    for before, after in changes:
        assert text.count(before) == 1, (source, before)
        text = text.replace(before, after)
    result = text.encode()
    (root / target).write_bytes(result)
    entries.append({"file": target, "preimage": hashlib.sha256(prior).hexdigest(),
                    "candidate": hashlib.sha256(result).hexdigest()})

edit("argument-retirement.rs", "payload-retirement.rs", [
    ("//! 🧹️ Retires the admitted argument owner through its original decoder and retained reply.",
     "//! 🧹️ Retires native clipboard payloads through their original decoder and retained reply."),
    ("    action_source::OwnedArgumentSource,\n", ""),
    ("pub struct ArgumentRetirement", "pub struct PayloadRetirement"),
    ("impl ArgumentRetirement {", "impl PayloadRetirement {"),
    ("""    pub fn select(source: &mut OwnedArgumentSource, body: usize, turn: OriginalSourceTurnIdentity)
        -> Result<impl FnOnce(&mut Self) + use<>, ValueError>
    {
        let (demand, work) = source.close_quote(body)?;
        if work == 0 { return Err(invalid()); }
        let context = ClipboardCloseContext { target: ClipboardCloseTarget::Arguments(source), body, turn };
        let producer = ClipboardCloseProducer::select(&context)?;
        let grant = StepContext::native_retirement_quote(demand, work).0;
        let offer = CloseOffer { turn, body, demand, grant, work };
        Ok(move |owner: &mut Self| {
            assert!(owner.terminal_is_empty());
            owner.authority = Some(OriginalEffectAuthority::new(producer));
            owner.offer = Some(offer);
        })""", """    pub fn select(target: ClipboardCloseTarget<'_>, body: usize, turn: OriginalSourceTurnIdentity)
        -> Result<Option<impl FnOnce(&mut Self) + use<>>, ValueError>
    {
        let quote = match &target {
            ClipboardCloseTarget::Arguments(source) => {
                let (demand, work) = source.close_quote(body)?;
                Some((demand, work, 1))
            }
            ClipboardCloseTarget::Native(packet) => packet.close_quote(body)?,
            ClipboardCloseTarget::Text(_) => return Err(invalid()),
        };
        let Some((demand, work, items)) = quote else { return Ok(None); };
        if work == 0 || items == 0 { return Err(invalid()); }
        let context = ClipboardCloseContext { target, body, turn };
        let producer = ClipboardCloseProducer::select(&context)?;
        let mut grant = StepContext::native_retirement_quote(demand, work).0;
        grant.maximum_items = items;
        let offer = CloseOffer { turn, body, demand, grant, work };
        Ok(Some(move |owner: &mut Self| {
            assert!(owner.terminal_is_empty());
            owner.authority = Some(OriginalEffectAuthority::new(producer));
            owner.offer = Some(offer);
        }))"""),
    ("        &mut self, source: &mut OwnedArgumentSource, output: &mut Option<NativePasteDecoderReceipt>,",
     "        &mut self, target: ClipboardCloseTarget<'_>, output: &mut Option<NativePasteDecoderReceipt>,"),
    ("            target: ClipboardCloseTarget::Arguments(source), body: offer.body, turn: offer.turn,",
     "            target, body: offer.body, turn: offer.turn,"),
    ("the idle original argument retirement producer", "the idle original payload retirement producer"),
    ("original argument retirement changed", "original payload retirement changed"),
])

old_ingress = (root / "ingress-owner.rs").read_text()
first = old_ingress.index("        if this.packet.is_some() {", old_ingress.index("    pub fn close_payload("))
last = old_ingress.index("        Ok(NativePayloadClose::Pending)\n    }", first)
edit("ingress-owner.rs", "ingress-payload-owner.rs", [
    ("argument_retirement::ArgumentRetirement, ", "payload_retirement::PayloadRetirement, "),
    ("    action_packet::{ActionPacket, ActionPacketFailure, ActionPacketStatus}, action_source::OwnedArgumentSource,",
     "    action_packet::{ActionPacket, ActionPacketFailure, ActionPacketStatus}, action_source::OwnedArgumentSource,\n    close_producer::ClipboardCloseTarget,"),
    ("    argument_retirement: ArgumentRetirement,", "    payload_retirement: PayloadRetirement,"),
    ("            argument_retirement: Default::default(),", "            payload_retirement: Default::default(),"),
    ("    /// 🧹️ Retires a standalone argument source after its receiving owners have drained.", "    /// 🧹️ Retires the original packet or standalone arguments after receiving has drained."),
    (old_ingress[first:last], """        if this.packet.is_some() && this.source.is_some() { return Err(invalid().into()); }
        if this.payload_retirement.can_retire() {
            replace_slot(cx, PayloadRetirement::custody_bytes(), || this.payload_retirement.retire())?;
            return Ok(NativePayloadClose::Pending);
        }
        let active = !this.payload_retirement.terminal_is_empty();
        let target = match (this.packet.as_mut(), this.source.as_mut()) {
            (Some(packet), None) if !active && packet.terminal_is_empty() => {
                replace_slot(cx, size_of_val(&this.packet), || this.packet = None)?;
                return Ok(NativePayloadClose::Pending);
            }
            (None, Some(source)) if !active && source.terminal_is_empty() => {
                replace_slot(cx, size_of_val(&this.source), || this.source = None)?;
                return Ok(NativePayloadClose::Pending);
            }
            (Some(packet), None) => ClipboardCloseTarget::Native(packet),
            (None, Some(source)) => ClipboardCloseTarget::Arguments(source),
            (None, None) if !active => return Ok(NativePayloadClose::Complete),
            _ => return Err(invalid().into()),
        };
        if active {
            this.payload_retirement.receive(target, &mut this.payload_receipt, cx)?;
        } else {
            let turn = cx.original_source_turn_identity().ok_or_else(invalid)?;
            let (grant, _) = cx.native_receiving_preview();
            let Some(admit) = PayloadRetirement::select(target, grant.maximum_copy_bytes, turn)? else {
                return Ok(NativePayloadClose::PacketResident);
            };
            replace_slot(cx, PayloadRetirement::custody_bytes(), || admit(&mut this.payload_retirement))?;
        }
"""),
])

edit("module.rs", "payload-module.rs", [
    ('#[path="argument-retirement.rs"]\npub mod argument_retirement;', '#[path="payload-retirement.rs"]\npub mod payload_retirement;'),
    ('#[path="ingress-owner.rs"]', '#[path="ingress-payload-owner.rs"]'),
])
(root / "payload-joined.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)
