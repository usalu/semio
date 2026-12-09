//! ✉️ Subject adapter of the ipc case: the wire crate of the dashboard daemon reads, writes and frames every shared message, the daemon built from it refuses the three kinds of bad greeting loudly, and the client describes how it differs from its daemon.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the Ajv and Node Buffer reference whose projections these are
//! @see ../../🌀️daemon/✉️ipc/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_daemon as _;

#[cfg(feature = "sut")]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{at, canonical, flag, hex, items, list, object, reencode, text, unhex, Daemon, Raw};
    use semio_framework_repo_dashboard_wire::client::Skew;
    use semio_framework_repo_dashboard_wire::ipc::{self, ClientMsg, ErrorCode, ServerMsg, SessionCommand};
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use std::time::Duration;

    const VECTORS: &str = "shared://🌀️control-plane/🔣️.json";
    const CONTROL_FRAMES: &str = "shared://🌀️control-plane/control-frames.json";
    const HANDSHAKE: &str = "shared://✉️ipc/handshake.json";
    const SKEW: &str = "shared://✉️ipc/skew.json";
    const SCHEMA: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json";

    fn schema(ctx: &Context<'_>) -> Result<Json, String> {
        parse_json(&std::fs::read_to_string(ctx.repo_root.join(SCHEMA)).map_err(|error| format!("{SCHEMA}: {error}"))?)
    }

    fn vectors(ctx: &Context<'_>, name: &str) -> Result<Vec<Json>, String> {
        Ok(items(ctx.input_json(VECTORS)?.get(name)))
    }

    fn type_of(message: &Json) -> String { message.str("type") }

    fn sorted(mut words: Vec<String>) -> Vec<String> { words.sort(); words.dedup(); words }

    fn words(values: Vec<String>) -> Json { list(values.iter().map(|value| text(value)).collect()) }

    /// ✅️ Every valid vector read and written again by the native codec.
    pub fn valid(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = vectors(ctx, "valid")?.iter().map(|message| {
            let survives = reencode(&message.to_string()).and_then(|written| parse_json(&written).ok()).is_some_and(|written| canonical(&written) == canonical(message));
            object(vec![("type", text(&type_of(message))), ("survives", flag(survives))])
        }).collect();
        Ok(Outcome::projection(object(vec![("vectors", list(rows))])))
    }

    /// 🚫️ Every invalid vector refused by the native codec.
    pub fn invalid(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = vectors(ctx, "invalid")?.iter().map(|message| object(vec![("refused", flag(reencode(&message.to_string()).is_none()))])).collect();
        Ok(Outcome::projection(object(vec![("vectors", list(rows))])))
    }

    fn variants(schema: &Json, definition: &str) -> Vec<Json> { items(at(schema, &["definitions", definition, "oneOf"])) }

    fn strings(values: Vec<Json>) -> Vec<String> { values.iter().filter_map(|value| if let Json::String(word) = value { Some(word.clone()) } else { None }).collect() }

    /// 🗺️ What the schema names and what the valid vectors and the native wire say of it.
    pub fn coverage(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (schema, valid) = (schema(ctx)?, vectors(ctx, "valid")?);
        let types = sorted(["ClientMessage", "ServerMessage"].iter().flat_map(|name| variants(&schema, name)).filter_map(|variant| at(&variant, &["properties", "type", "const"]).map(|value| value.to_string().trim_matches('"').to_string())).collect());
        let statuses = sorted(strings(items(at(&schema, &["definitions", "Session", "properties", "status", "enum"]))));
        let error = variants(&schema, "ServerMessage").into_iter().find(|variant| at(variant, &["properties", "type", "const"]).is_some_and(|value| value.to_string() == "\"error\"")).ok_or("the schema has no error message")?;
        let codes = sorted(strings(items(at(&error, &["properties", "code", "enum"]))));
        let sessions: Vec<Json> = valid.iter().flat_map(|message| { let mut found = items(message.get("sessions")); found.extend(message.get("session").cloned()); found }).collect();
        let missing = |names: &[String], seen: Vec<String>| words(names.iter().filter(|name| !seen.contains(name)).cloned().collect());
        let native = sorted(ErrorCode::ALL.iter().map(|code| code.as_str().to_string()).collect());
        Ok(Outcome::projection(object(vec![
            ("messageTypes", words(types.clone())),
            ("typesWithoutVector", missing(&types, valid.iter().map(type_of).collect())),
            ("statuses", words(statuses.clone())),
            ("statusesWithoutVector", missing(&statuses, sessions.iter().map(|session| session.str("status")).collect())),
            ("errorCodes", words(codes.clone())),
            ("codesWithoutVector", missing(&codes, valid.iter().map(|message| message.str("code")).collect())),
            ("nativeErrorCodes", words(native)),
        ])))
    }

    /// 🧱️ The bytes of every shared frame and whether every control frame comes out whole from single-byte pieces.
    pub fn frames(ctx: &Context<'_>) -> Result<Outcome, String> {
        let chunks = vectors(ctx, "frames")?.iter().map(|frame| {
            let kind = frame.get("kind").map_or(0, |kind| kind.to_string().parse::<u8>().unwrap_or(0));
            let built = ipc::chunk_frame(kind, &frame.str("session_id"), &unhex(&frame.str("data_hex"))).map_err(|error| error.to_string())?;
            Ok(object(vec![("name", text(&frame.str("name"))), ("frameHex", text(&hex(&built)))]))
        }).collect::<Result<Vec<_>, String>>()?;
        let controls = items(ctx.input_json(CONTROL_FRAMES)?.get("cases")).iter().map(|case| {
            let built = ipc::frame(ipc::KIND_CONTROL, case.str("payload").as_bytes()).map_err(|error| error.to_string())?;
            let mut buffer = ipc::FrameBuffer::default();
            let mut whole = Vec::new();
            for byte in &built {
                buffer.extend(std::slice::from_ref(byte));
                while let Some((kind, payload)) = buffer.next_frame().map_err(|error| error.to_string())? { whole.push((kind, payload.to_vec())); }
            }
            let reassembled = whole.len() == 1 && whole[0].0 == ipc::KIND_CONTROL && whole[0].1 == case.str("payload").as_bytes();
            Ok(object(vec![("name", text(&case.str("name"))), ("frameHex", text(&hex(&built))), ("reassembled", flag(reassembled))]))
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(object(vec![("chunks", list(chunks)), ("controls", list(controls))])))
    }

    fn first_error(messages: &[ServerMsg]) -> String {
        messages.iter().find_map(|message| if let ServerMsg::Error { code, .. } = message { Some(code.map_or("", ErrorCode::as_str).to_string()) } else { None }).unwrap_or_default()
    }

    /// 🚨️ A live daemon answering a missing greeting, a foreign protocol and an unreadable message.
    pub fn refusals(ctx: &Context<'_>) -> Result<Outcome, String> {
        ctx.input(HANDSHAKE)?;
        let daemon = Daemon::start(ctx, "ipc-refusals");
        let within = Duration::from_secs(2);
        let mut first = Raw::connect(&daemon.root);
        first.send(&ClientMsg::Spawn { session_id: "task".into(), command: Box::new(SessionCommand { cmd: "node".into(), cols: 100, rows: 30, ..Default::default() }) });
        let opening = first.controls(within);
        let missing = first_error(&opening);
        first.send(&ClientMsg::Hello { client_id: "raw".into(), protocol: ipc::PROTOCOL, build_id: "another-build".into(), env: Vec::new() });
        first.send(&ClientMsg::Ping {});
        let served = opening.iter().any(|message| matches!(message, ServerMsg::Attached { .. })) && first.controls(within).iter().any(|message| matches!(message, ServerMsg::Pong {}));
        let mut second = Raw::connect(&daemon.root);
        second.send(&ClientMsg::Hello { client_id: "raw".into(), protocol: ipc::PROTOCOL + 1, build_id: ipc::build_id().into(), env: Vec::new() });
        let foreign = first_error(&second.controls(within));
        let _ = second.controls(within);
        let mut third = Raw::connect(&daemon.root);
        third.send(&ClientMsg::Hello { client_id: "raw".into(), protocol: ipc::PROTOCOL, build_id: ipc::build_id().into(), env: Vec::new() });
        let _ = third.controls(within);
        third.write(&ipc::frame(ipc::KIND_CONTROL, b"not json").map_err(|error| error.to_string())?);
        let unreadable = first_error(&third.controls(within));
        Ok(Outcome::projection(object(vec![
            ("missingGreeting", object(vec![("code", text(&missing)), ("otherBuildServed", flag(served))])),
            ("foreignProtocol", object(vec![("code", text(&foreign)), ("disconnected", flag(second.ended))])),
            ("unreadable", object(vec![("code", text(&unreadable))])),
        ])))
    }

    fn revision(row: &Json, field: &str) -> u32 { row.get(field).map_or(0, |value| value.to_string().parse().unwrap_or(0)) }

    /// 📏️ How the native client describes the difference between itself and its daemon.
    pub fn skew(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = ctx.input_json(SKEW)?;
        let described = |name: &str| -> Result<Json, String> {
            let row = rows.get(name).ok_or_else(|| format!("{SKEW} has no {name}"))?;
            let skew = Skew { client_protocol: revision(row, "clientProtocol"), daemon_protocol: revision(row, "daemonProtocol"), client_build: row.str("clientBuild"), daemon_build: row.str("daemonBuild") };
            let sentence = skew.describe();
            let names = items(row.get("names")).iter().all(|word| matches!(word, Json::String(word) if sentence.contains(word.as_str())));
            Ok(object(vec![("incompatible", flag(skew.incompatible())), ("names", flag(names))]))
        };
        Ok(Outcome::projection(object(vec![("build", described("build")?), ("protocol", described("protocol")?)])))
    }
}

/// 🎯️ Subject role only — the reference is Ajv and Node's Buffer in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("valid-vectors-survive", subject::valid)
        .subject("invalid-vectors-refused", subject::invalid)
        .subject("vectors-cover-schema", subject::coverage)
        .subject("frames-carry-same-bytes", subject::frames)
        .subject("refusals-are-loud", subject::refusals)
        .subject("skew-is-described", subject::skew);
    built
}
